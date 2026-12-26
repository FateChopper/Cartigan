package dev.thor.cartigan;

import android.content.ContentResolver;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.database.Cursor;
import android.media.MediaMetadataRetriever;
import android.net.Uri;
import android.provider.DocumentsContract;
import android.provider.DocumentsContract.Document;
import java.io.File;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.List;
import java.util.HashMap;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * The folder with the player's own music. Reading what is written in a file takes time, so it happens
 * once for each file and is kept until the file changes.
 */
final class Songs {
    /** The preferences and the name in them that the folder is saved under. */
    static final String PLACE = "music", FOLDER = "folder";
    private static final int MOST = 5_000, DEEP = 8;
    private static final Set<String> KINDS = Set.of("mp3", "flac", "m4a", "aac", "ogg", "oga", "opus", "wav");
    private static final Set<String> COVERS = Set.of("cover", "folder", "front", "album", "albumart");
    private static final Set<String> PICTURES = Set.of("jpg", "jpeg", "png", "webp");
    private static final long PAUSE = 20_000, TELL = 400, SHOW = 6_000;
    private final Context context;
    private final ContentResolver resolver;
    private final Folders folders;
    private final SharedPreferences saved;
    private final File list;
    private final Runnable news;
    private final Covers covers;
    private final ExecutorService work = Executors.newSingleThreadExecutor();
    private long looked = -PAUSE;
    private boolean stale = true;
    /** What Rust knows. Only the one thread of `work` uses it. */
    private String told;
    private JSONArray sent;
    /** The songs from the last time that the folder was read. Only that thread uses it too. */
    private JSONArray latest;

    Songs(Context context, Folders folders, Runnable news) {
        this.context = context.getApplicationContext();
        this.folders = folders;
        this.news = news;
        covers = new Covers(this.context);
        resolver = context.getContentResolver();
        saved = context.getSharedPreferences(PLACE, Context.MODE_PRIVATE);
        list = new File(context.getFilesDir(), "songs.json");
    }

    Uri chosen() {
        String link = saved.getString(FOLDER, null);
        return link == null ? null : Uri.parse(link);
    }

    /** Keeps read access after a restart, and gives up the folder from before. */
    void choose(Uri tree) {
        String before = saved.getString(FOLDER, null), link = tree.toString();
        resolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION);
        saved.edit().putString(FOLDER, link).apply();
        if (before != null && !before.equals(link) && !folders.uses(before)) {
            try {
                resolver.releasePersistableUriPermission(Uri.parse(before), Intent.FLAG_GRANT_READ_URI_PERMISSION);
            } catch (SecurityException alreadyGone) {
                // The card it was on may have been removed.
            }
        }
        look(true);
    }

    /** Reads the folder again. Unless something `changed`, not more often than makes sense. */
    void look(boolean changed) {
        long now = android.os.SystemClock.elapsedRealtime();
        if (!changed && now - looked < PAUSE || work.isShutdown()) return;
        looked = now;
        stale = false;
        work.execute(this::read);
    }

    /** A card came or went, so what is known may be wrong. */
    void moved() { stale = true; }

    /** Reads the folder if that never happened, or if a card moved since. */
    void check() {
        if (stale) look(true);
    }

    void close() {
        covers.close();
        work.shutdownNow();
    }

    private void read() {
        Uri tree = chosen();
        latest = null;
        if (tree == null) {
            tell(null, new JSONArray());
            return;
        }
        String root = DocumentsContract.getTreeDocumentId(tree), name = Folders.called(root);
        if (!folders.exists(DocumentsContract.buildDocumentUriUsingTree(tree, root).toString())) {
            // The card is out. It may come back.
            tell(name, new JSONArray());
            return;
        }
        Map<String, JSONObject> known = known(tree);
        if (told == null && !known.isEmpty()) tell(name, new JSONArray(known.values()));
        try {
            JSONArray found = scan(tree, root, name, known);
            if (found == null) return;
            tell(name, found);
            latest = found;
            covers.look(found, () -> {
                if (work.isShutdown()) return;
                work.execute(() -> {
                    if (latest == found) dress(name, found);
                });
            });
            keep(tree, found);
        } catch (IOException | JSONException | RuntimeException gone) {
            // What was known stays. A song that is gone says so when it should play.
            if (known.isEmpty() && latest == null) tell(name, new JSONArray());
            else Native.songsLooked(-1, Native.now());
            news.run();
        }
    }

    private void tell(String name, JSONArray rows) {
        rows = covers.dressed(rows);
        String all = name + rows;
        // Without news, only the search is over.
        boolean same = all.equals(told);
        told = all;
        sent = rows;
        if (same) Native.songsLooked(-1, Native.now());
        else Native.songs(name, rows.toString(), Native.now());
        news.run();
    }

    /** Only the covers are new, so the player keeps its place in everything else. */
    private void dress(String name, JSONArray songs) {
        JSONArray rows = covers.dressed(songs);
        JSONObject fresh = new JSONObject();
        try {
            for (int i = 0; i < rows.length(); i++) {
                String cover = rows.getJSONObject(i).optString("cover");
                if (!cover.equals(sent.getJSONObject(i).optString("cover"))) fresh.put(rows.getJSONObject(i).getString("uri"), cover);
            }
        } catch (JSONException impossible) {
            return;
        }
        if (fresh.length() == 0) return;
        told = name + rows;
        sent = rows;
        Native.songCovers(fresh.toString(), Native.now());
        news.run();
    }

    /** The songs from the last time, by their address. */
    private Map<String, JSONObject> known(Uri tree) {
        Map<String, JSONObject> all = new java.util.LinkedHashMap<>();
        try {
            JSONObject kept = new JSONObject(new String(Files.readAllBytes(list.toPath()), StandardCharsets.UTF_8));
            if (!tree.toString().equals(kept.getString(FOLDER))) return all;
            JSONArray rows = kept.getJSONArray("songs");
            for (int i = 0; i < rows.length(); i++) all.put(rows.getJSONObject(i).getString("uri"), rows.getJSONObject(i));
        } catch (IOException | JSONException none) {
            all.clear();
        }
        return all;
    }

    private void keep(Uri tree, JSONArray rows) throws IOException, JSONException {
        File part = new File(list.getPath() + ".part");
        String text = new JSONObject().put(FOLDER, tree.toString()).put("songs", rows).toString();
        Files.write(part.toPath(), text.getBytes(StandardCharsets.UTF_8));
        Files.move(part.toPath(), list.toPath(), StandardCopyOption.REPLACE_EXISTING);
    }

    private record Place(String id, int depth) {}

    /** Every song in the folder and the folders in it, or null if nobody waits for them any more. */
    private JSONArray scan(Uri tree, String root, String name, Map<String, JSONObject> known) throws IOException, JSONException {
        JSONArray found = new JSONArray();
        ArrayDeque<Place> open = new ArrayDeque<>();
        open.add(new Place(root, 0));
        long spoke = android.os.SystemClock.elapsedRealtime(), showed = spoke;
        String[] columns = {Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE,
                Document.COLUMN_SIZE, Document.COLUMN_LAST_MODIFIED};
        while (!open.isEmpty() && found.length() < MOST) {
            if (!waited()) return null;
            Place place = open.remove();
            List<Place> inside = new ArrayList<>();
            Map<String, JSONObject> songs = new java.util.LinkedHashMap<>();
            String cover = "";
            Uri children = DocumentsContract.buildChildDocumentsUriUsingTree(tree, place.id);
            try (Cursor rows = resolver.query(children, columns, null, null, null)) {
                if (rows == null) throw new IOException("No listing");
                while (rows.moveToNext()) {
                    String id = rows.getString(0), file = rows.getString(1);
                    if (id == null || file == null || file.startsWith(".")) continue;
                    if (Document.MIME_TYPE_DIR.equals(rows.getString(2))) {
                        if (place.depth < DEEP) inside.add(new Place(id, place.depth + 1));
                        continue;
                    }
                    int dot = file.lastIndexOf('.');
                    String kind = file.substring(dot + 1).toLowerCase(Locale.ROOT);
                    String uri = DocumentsContract.buildDocumentUriUsingTree(tree, id).toString();
                    if (KINDS.contains(kind)) {
                        songs.put(uri, new JSONObject().put("uri", uri).put("file", file)
                                .put("size", rows.getLong(3)).put("changed", rows.getLong(4)));
                    } else if (dot > 0 && PICTURES.contains(kind) && COVERS.contains(file.substring(0, dot).toLowerCase(Locale.ROOT))) {
                        cover = uri;
                    }
                }
                open.addAll(inside);
            } catch (IOException | RuntimeException closed) {
                if (place.depth == 0) throw closed;
                // One folder that can't be read leaves the others alone, and what was known of it stays.
                songs.clear();
                for (Map.Entry<String, JSONObject> song : known.entrySet()) {
                    String id = DocumentsContract.getDocumentId(Uri.parse(song.getKey()));
                    if (id.startsWith(place.id + "/") && found.length() < MOST) found.put(song.getValue());
                }
            }
            for (JSONObject song : songs.values()) {
                if (!waited()) return null;
                if (found.length() >= MOST) break;
                JSONObject before = known.get(song.getString("uri"));
                if (before != null && before.optLong("size") == song.getLong("size") && before.optLong("changed") == song.getLong("changed")
                        && before.optString("beside").equals(cover)) {
                    found.put(before);
                } else {
                    if (!facts(song, cover)) continue;
                    found.put(song);
                    long now = android.os.SystemClock.elapsedRealtime();
                    if (known.isEmpty() && now - showed > SHOW) {
                        // The first time takes long, so what is there already can play.
                        Native.songs(name, found.toString(), Native.now());
                        showed = now;
                        spoke = 0;
                    }
                    if (now - spoke > TELL) {
                        Native.songsLooked(found.length(), Native.now());
                        news.run();
                        spoke = now;
                    }
                }
            }
        }
        return found;
    }

    /** A game has the card and the processor for itself. Returns false if nobody needs the answer any more. */
    static boolean waited() {
        try {
            while (Native.plays()) Thread.sleep(3000);
            return !Thread.interrupted();
        } catch (InterruptedException closed) {
            return false;
        }
    }

    /** Adds what is written in the file. Returns false if Android can't read it as music. */
    private boolean facts(JSONObject song, String cover) throws JSONException {
        try (MediaMetadataRetriever file = new MediaMetadataRetriever()) {
            file.setDataSource(context, Uri.parse(song.getString("uri")));
            Map<String, Integer> texts = new HashMap<>();
            texts.put("title", MediaMetadataRetriever.METADATA_KEY_TITLE);
            texts.put("artist", MediaMetadataRetriever.METADATA_KEY_ARTIST);
            texts.put("group", MediaMetadataRetriever.METADATA_KEY_ALBUMARTIST);
            texts.put("album", MediaMetadataRetriever.METADATA_KEY_ALBUM);
            for (Map.Entry<String, Integer> text : texts.entrySet()) {
                String value = file.extractMetadata(text.getValue());
                if (value != null && !value.isBlank()) song.put(text.getKey(), value.strip());
            }
            int disc = number(file.extractMetadata(MediaMetadataRetriever.METADATA_KEY_DISC_NUMBER));
            int track = number(file.extractMetadata(MediaMetadataRetriever.METADATA_KEY_CD_TRACK_NUMBER));
            song.put("number", Math.max(0, Math.min(99, disc) - 1) * 1000 + Math.min(999, track));
            song.put("seconds", number(file.extractMetadata(MediaMetadataRetriever.METADATA_KEY_DURATION)) / 1000.0);
            // A picture next to the songs is quicker to read than one inside.
            song.put("beside", cover);
            song.put("cover", !cover.isEmpty() ? cover : file.getEmbeddedPicture() != null ? "in" : "");
            return true;
        } catch (IOException | RuntimeException unreadable) {
            return false;
        }
    }

    /** The number at the start of a text such as "3/12". */
    private static int number(String text) {
        if (text == null) return 0;
        int end = 0;
        while (end < text.length() && end < 9 && Character.isDigit(text.charAt(end))) end++;
        return end == 0 ? 0 : Integer.parseInt(text.substring(0, end));
    }
}

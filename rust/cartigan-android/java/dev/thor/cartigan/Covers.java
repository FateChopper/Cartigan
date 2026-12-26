package dev.thor.cartigan;

import android.content.Context;
import android.content.SharedPreferences;
import android.net.ConnectivityManager;
import android.net.Uri;
import android.os.SystemClock;
import java.io.File;
import java.nio.charset.StandardCharsets;
import java.util.LinkedHashMap;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicInteger;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * Covers of albums that have none in their folder or files. MusicBrainz says which album it is, and
 * the Cover Art Archive has the picture. Each album is looked for once, and its cover stays here.
 */
final class Covers {
    /** MusicBrainz allows one question a second. */
    private static final long GAP = 1_200;
    /** An album that wasn't found may be there later. */
    private static final long AGAIN = 60L * 24 * 60 * 60 * 1000, DAY = 24L * 60 * 60 * 1000;
    /** New covers show up together, because every song in the list is told again. */
    private static final long SHOW = 4_000;
    private final ConnectivityManager network;
    /** MusicBrainz wants a version and a link from every app, to reach whoever makes it. */
    private final String name;
    private final File folder;
    private final SharedPreferences missed;
    private final ExecutorService work = Executors.newSingleThreadExecutor();
    /** Counts the searches, so that an older one stops. */
    private final AtomicInteger round = new AtomicInteger();

    /** What is written in the files of an album about it. */
    private record Album(String artist, String name) {
        File file(File folder) {
            byte[] text = (artist + "\n" + name).toLowerCase(Locale.ROOT).getBytes(StandardCharsets.UTF_8);
            return new File(folder, java.util.UUID.nameUUIDFromBytes(text) + ".webp");
        }
    }

    Covers(Context context) {
        name = "Cartigan/" + Device.version(context) + " ( https://github.com/FateChopper/Cartigan )";
        network = context.getSystemService(ConnectivityManager.class);
        folder = new File(context.getFilesDir(), "albums");
        missed = context.getSharedPreferences("covers", Context.MODE_PRIVATE);
    }

    void close() {
        round.incrementAndGet();
        work.shutdownNow();
    }

    private static Album album(JSONObject song) {
        String artist = song.optString("group", song.optString("artist")), name = song.optString("album");
        return artist.isEmpty() || name.isEmpty() ? null : new Album(artist, name);
    }

    /** The same songs, with the covers that were found for them. */
    JSONArray dressed(JSONArray songs) {
        try {
            JSONArray all = new JSONArray(songs.toString());
            Map<Album, String> found = new LinkedHashMap<>();
            for (int i = 0; i < all.length(); i++) {
                JSONObject song = all.getJSONObject(i);
                Album album = song.optString("cover").isEmpty() ? album(song) : null;
                if (album == null) continue;
                String cover = found.computeIfAbsent(album, one -> {
                    File file = one.file(folder);
                    return file.exists() ? Uri.fromFile(file).toString() : "";
                });
                song.put("cover", cover);
            }
            return all;
        } catch (JSONException impossible) {
            return songs;
        }
    }

    /** Looks for what is missing, and calls `news` whenever there are new covers. */
    void look(JSONArray songs, Runnable news) {
        if (work.isShutdown()) return;
        int own = round.incrementAndGet();
        work.execute(() -> {
            // One song with a cover is enough for its album.
            Map<Album, Boolean> albums = new LinkedHashMap<>();
            for (int i = 0; i < songs.length(); i++) {
                JSONObject song = songs.optJSONObject(i);
                Album album = song == null ? null : album(song);
                if (album != null) albums.merge(album, !song.optString("cover").isEmpty(), Boolean::logicalOr);
            }
            boolean fresh = false;
            long told = SystemClock.elapsedRealtime();
            for (Map.Entry<Album, Boolean> entry : albums.entrySet()) {
                File file = entry.getKey().file(folder);
                long since = System.currentTimeMillis() - missed.getLong(file.getName(), 0);
                if (entry.getValue() || file.exists() || since >= 0 && since < AGAIN) continue;
                if (!Songs.waited()) break;
                // Nobody pays for covers by the megabyte, and offline there is nothing to ask.
                if (round.get() != own || network.getActiveNetwork() == null || network.isActiveNetworkMetered()) break;
                Found found = find(entry.getKey(), file);
                if (found == Found.NOBODY) break;
                long back = found == Found.TROUBLE ? AGAIN - DAY : 0;
                if (found != Found.HERE) missed.edit().putLong(file.getName(), System.currentTimeMillis() - back).apply();
                fresh |= found == Found.HERE;
                if (fresh && SystemClock.elapsedRealtime() - told > SHOW) {
                    news.run();
                    told = SystemClock.elapsedRealtime();
                    fresh = false;
                }
            }
            if (fresh) news.run();
        });
    }

    /** What came of a search. After trouble with one album the next one has its turn, and with nobody there no other. */
    private enum Found { HERE, NONE, TROUBLE, NOBODY }

    private static Found failed(int status) {
        return status == 0 || status == 429 || status == 503 ? Found.NOBODY : Found.TROUBLE;
    }

    private Found find(Album album, File file) {
        String question = Native.albumQuestion(album.artist, album.name);
        if (question == null) return Found.NONE;
        SystemClock.sleep(GAP);
        Web.Answer answer = Web.get(question, "", name);
        if (answer.status() != 200) return failed(answer.status());
        for (String address : Native.albumCovers(answer.text(), album.artist, album.name).split("\n")) {
            if (address.isEmpty()) continue;
            Web.Answer picture = Web.get(address, "", name);
            if (picture.status() == 404) continue;
            // Pictures come from many servers, so one that is down says nothing about the next.
            if (picture.status() == 0 && network.getActiveNetwork() != null) return Found.TROUBLE;
            if (picture.status() != 200) return failed(picture.status());
            if (!folder.isDirectory() && !folder.mkdirs()) return Found.NOBODY;
            int kept = Pictures.keep(picture.body(), file, 0);
            if (kept == 200) return Found.HERE;
            // Without room for it, the next one won't fit either.
            if (kept != 415) return Found.NOBODY;
        }
        return Found.NONE;
    }
}

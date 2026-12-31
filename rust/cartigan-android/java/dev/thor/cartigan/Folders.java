package dev.thor.cartigan;

import android.content.ContentResolver;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.UriPermission;
import android.database.Cursor;
import android.net.Uri;
import android.os.Environment;
import android.os.storage.StorageManager;
import android.os.storage.StorageVolume;
import android.provider.DocumentsContract;
import android.provider.DocumentsContract.Document;
import java.io.FileNotFoundException;
import java.io.IOException;
import java.io.InputStream;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;

/** Read-only access to the folders the player picked. */
final class Folders {
    static final String ROMS = "roms", ES_DE = "esde", MORE = "more";
    /** Where the ROMs folders are saved. The same number is in Rust. */
    private static final String[] ALL_ROMS = {ROMS, "roms2", "roms3", "roms4"};
    private final ContentResolver resolver;
    private final SharedPreferences saved;
    /** Songs.java keeps its folder there. */
    private final SharedPreferences music;
    private Saves saves;
    /** What was chosen before a change that no scan has confirmed yet. */
    private Map<String, ?> working;
    /** Goes up with every choice, so a scan of older folders settles nothing. */
    private int choice;

    Folders(Context context) {
        resolver = context.getContentResolver();
        saved = context.getSharedPreferences("folders", Context.MODE_PRIVATE);
        music = context.getSharedPreferences(Songs.PLACE, Context.MODE_PRIVATE);
    }

    void watch(Saves saves) { this.saves = saves; }

    synchronized List<String> libraryLinks() {
        return links();
    }

    /**
     * Keeps read access after a restart. A ROMs or ES-DE folder replaces the ones chosen before.
     * Those are only given up by settle, after the new ones worked. MORE adds a ROMs folder. Returns false if that folder was there already.
     */
    synchronized boolean choose(String kind, Uri tree) {
        String link = tree.toString();
        if (kind.equals(MORE) && links(ALL_ROMS).contains(link)) return false;
        resolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION);
        if (working == null) working = saved.getAll();
        choice++;
        SharedPreferences.Editor edit = saved.edit();
        if (kind.equals(MORE)) {
            for (String place : ALL_ROMS) {
                if (saved.contains(place)) continue;
                edit.putString(place, link);
                break;
            }
        } else {
            if (kind.equals(ROMS)) for (String place : ALL_ROMS) edit.remove(place);
            edit.putString(kind, link);
        }
        edit.apply();
        return true;
    }

    synchronized int choice() { return choice; }

    /** Ends a scan. The folders it used stay if they worked. Otherwise the ones before come back. */
    synchronized void settle(boolean worked, int scanned) {
        if (working == null || scanned != choice) return;
        if (!worked && (working.get(ROMS) != null)) {
            SharedPreferences.Editor edit = saved.edit().clear();
            for (Map.Entry<String, ?> row : working.entrySet()) edit.putString(row.getKey(), (String) row.getValue());
            edit.apply();
        }
        working = null;
        List<String> used = links();
        used.add(music.getString(Songs.FOLDER, ""));
        if (saves != null) used.addAll(saves.links());
        for (UriPermission grant : resolver.getPersistedUriPermissions()) {
            if (used.contains(grant.getUri().toString())) continue;
            try {
                resolver.releasePersistableUriPermission(grant.getUri(), Intent.FLAG_GRANT_READ_URI_PERMISSION);
            } catch (SecurityException alreadyGone) {
                // The card it was on may have been removed.
            }
        }
    }

    private List<String> links(String... places) {
        List<String> found = new ArrayList<>();
        for (String place : places) {
            String link = saved.getString(place, null);
            if (link != null) found.add(link);
        }
        return found;
    }

    private List<String> links() {
        List<String> all = links(ALL_ROMS);
        all.addAll(links(ES_DE));
        return all;
    }

    /** What Settings calls the chosen folders. Asks no card, so it also works without one. */
    String[] names(String kind) {
        List<String> names = new ArrayList<>();
        for (String link : kind.equals(ROMS) ? links(ALL_ROMS) : links(ES_DE)) {
            names.add(called(DocumentsContract.getTreeDocumentId(Uri.parse(link))));
        }
        return names.toArray(new String[0]);
    }

    /** The name of a folder, from its document id. */
    static String called(String id) {
        String name = id.substring(Math.max(id.lastIndexOf('/'), id.lastIndexOf(':')) + 1);
        boolean card = !id.startsWith("primary:") && id.contains(":");
        return name.isEmpty() ? (card ? "Whole card" : "Whole storage") : card ? name + " on card" : name;
    }

    /** Whether games or ES-DE are in this folder. Folders from before an unfinished scan count too. */
    synchronized boolean uses(String link) {
        return links().contains(link) || working != null && working.containsValue(link);
    }

    /** Every card and drive with a chosen folder, by the name that starts its document ids, and "out" or "in", in turn. */
    String[] cards(Context context) {
        java.util.Map<String, String> cards = new java.util.TreeMap<>();
        for (String link : links()) {
            Uri tree = Uri.parse(link);
            String id = DocumentsContract.getTreeDocumentId(tree);
            int end = id.indexOf(':');
            if (!"com.android.externalstorage.documents".equals(tree.getAuthority()) || end < 0) continue;
            String card = id.substring(0, end);
            if (!card.equals("primary") && !card.equals("home")) cards.put(card, "out");
        }
        for (StorageVolume volume : context.getSystemService(StorageManager.class).getStorageVolumes()) {
            String state = volume.getState();
            if (volume.getUuid() == null || !state.equals(Environment.MEDIA_MOUNTED) && !state.equals(Environment.MEDIA_MOUNTED_READ_ONLY)) continue;
            cards.replaceAll((card, place) -> card.equalsIgnoreCase(volume.getUuid()) ? "in" : place);
        }
        List<String> rows = new ArrayList<>();
        cards.forEach((card, place) -> {
            rows.add(card);
            rows.add(place);
        });
        return rows.toArray(new String[0]);
    }

    Uri chosen(String kind) {
        String tree = saved.getString(kind, null);
        return tree == null ? null : Uri.parse(tree);
    }

    /** Link, document id and name of every chosen folder, in turn. */
    String[] trees() {
        List<String> rows = new ArrayList<>();
        for (String link : links()) {
            Uri tree = Uri.parse(link);
            String id = DocumentsContract.getTreeDocumentId(tree);
            rows.add(link);
            rows.add(id);
            rows.add(name(tree, id));
        }
        return rows.toArray(new String[0]);
    }

    private String name(Uri tree, String id) {
        Uri document = DocumentsContract.buildDocumentUriUsingTree(tree, id);
        try (Cursor row = resolver.query(document, new String[] {Document.COLUMN_DISPLAY_NAME}, null, null, null)) {
            if (row != null && row.moveToFirst() && row.getString(0) != null) return row.getString(0);
        } catch (RuntimeException unavailable) {
            // The listing that follows reports the problem.
        }
        return id.substring(id.lastIndexOf('/') + 1);
    }

    /** Called from Rust. Id, name and "d" for a folder, in turn. */
    @SuppressWarnings("unused")
    String[] list(String tree, String folder) throws IOException {
        Uri children = DocumentsContract.buildChildDocumentsUriUsingTree(Uri.parse(tree), folder);
        String[] columns = {Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE};
        try (Cursor rows = resolver.query(children, columns, null, null, null)) {
            if (rows == null) throw new IOException("No listing");
            if (rows.getExtras().getBoolean(DocumentsContract.EXTRA_LOADING)) throw new IOException("Still loading");
            String problem = rows.getExtras().getString(DocumentsContract.EXTRA_ERROR);
            if (problem != null) throw new IOException(problem);
            List<String> found = new ArrayList<>(rows.getCount() * 3);
            while (rows.moveToNext()) {
                String id = rows.getString(0), name = rows.getString(1);
                if (id == null || name == null) continue;
                found.add(id);
                found.add(name);
                found.add(Document.MIME_TYPE_DIR.equals(rows.getString(2)) ? "d" : "f");
            }
            return found.toArray(new String[0]);
        } catch (RuntimeException unavailable) {
            throw new IOException(unavailable);
        }
    }

    /** Called from Rust. */
    @SuppressWarnings("unused")
    InputStream open(String uri) throws IOException {
        try {
            InputStream stream = resolver.openInputStream(Uri.parse(uri));
            if (stream == null) throw new FileNotFoundException(uri);
            return stream;
        } catch (RuntimeException unavailable) {
            throw new IOException(unavailable);
        }
    }

    boolean exists(String uri) {
        try (Cursor row = resolver.query(Uri.parse(uri), new String[] {Document.COLUMN_DOCUMENT_ID}, null, null, null)) {
            return row != null && row.moveToFirst();
        } catch (RuntimeException unavailable) {
            return false;
        }
    }
}

package dev.thor.cartigan;

import android.content.ContentResolver;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.database.Cursor;
import android.net.Uri;
import android.provider.DocumentsContract;
import android.provider.DocumentsContract.Document;
import java.io.FileNotFoundException;
import java.io.IOException;
import java.io.InputStream;
import java.util.ArrayList;
import java.util.List;

/** Read-only access to the folders the player picked. */
final class Folders {
    static final String ROMS = "roms", ES_DE = "esde";
    private final ContentResolver resolver;
    private final SharedPreferences saved;

    Folders(Context context) {
        resolver = context.getContentResolver();
        saved = context.getSharedPreferences("folders", Context.MODE_PRIVATE);
    }

    /** Keeps read access after a restart and gives up the folder this one replaces. */
    void choose(String kind, Uri tree) {
        resolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION);
        String old = saved.getString(kind, null);
        saved.edit().putString(kind, tree.toString()).apply();
        String other = saved.getString(kind.equals(ROMS) ? ES_DE : ROMS, null);
        if (old == null || old.equals(tree.toString()) || old.equals(other)) return;
        try {
            resolver.releasePersistableUriPermission(Uri.parse(old), Intent.FLAG_GRANT_READ_URI_PERMISSION);
        } catch (SecurityException alreadyGone) {
            // The card it was on may have been removed.
        }
    }

    Uri chosen(String kind) {
        String tree = saved.getString(kind, null);
        return tree == null ? null : Uri.parse(tree);
    }

    /** Link, document id and name of every chosen folder, in turn. */
    String[] trees() {
        List<String> rows = new ArrayList<>();
        for (String kind : new String[] {ROMS, ES_DE}) {
            Uri tree = chosen(kind);
            if (tree == null) continue;
            String id = DocumentsContract.getTreeDocumentId(tree);
            rows.add(tree.toString());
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

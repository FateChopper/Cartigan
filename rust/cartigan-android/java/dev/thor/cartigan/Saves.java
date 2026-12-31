package dev.thor.cartigan;

import android.content.ContentResolver;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.database.Cursor;
import android.net.Uri;
import android.provider.DocumentsContract;
import android.provider.DocumentsContract.Document;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.Locale;

/**
 * Battery saves carried through a folder the player already mirrors. File work stays off the
 * main thread. ROM folders are never written.
 */
final class Saves {
    static final String SAVES = "saves", SYNC = "sync";
    private static final int DEEP = 4;
    private final ContentResolver resolver;
    private final SharedPreferences saved;
    private final Folders folders;
    private final File cache;

    Saves(Context context, Folders folders) {
        resolver = context.getContentResolver();
        saved = context.getSharedPreferences("save-sync", Context.MODE_PRIVATE);
        this.folders = folders;
        cache = new File(context.getCacheDir(), "save-sync");
    }

    Uri chosen(boolean sync) {
        String link = saved.getString(sync ? SYNC : SAVES, null);
        return link == null ? null : Uri.parse(link);
    }

    String name(boolean sync) {
        Uri tree = chosen(sync);
        if (tree == null) return "";
        return Folders.called(DocumentsContract.getTreeDocumentId(tree));
    }

    /** Keeps read and write access. ROM folders are refused. */
    boolean choose(boolean sync, Uri tree) {
        String link = tree.toString();
        if (folders.uses(link)) return false;
        int flags = Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION;
        resolver.takePersistableUriPermission(tree, flags);
        String before = saved.getString(sync ? SYNC : SAVES, null);
        saved.edit().putString(sync ? SYNC : SAVES, link).apply();
        if (before != null && !before.equals(link) && !folders.uses(before) && !before.equals(chosen(!sync) == null ? "" : chosen(!sync).toString())) {
            try {
                resolver.releasePersistableUriPermission(Uri.parse(before), flags);
            } catch (SecurityException alreadyGone) {
                // The card it was on may have been removed.
            }
        }
        return true;
    }

    /**
     * Copies saves for one game, or every save when `path` is empty. Returns what to tell the
     * player, or null when there is nothing to do.
     */
    String run(boolean pull, boolean push, String system, String path) {
        if (!Native.saveSync()) return null;
        if (Native.inConsole() && !(pull && !push)) {
            return "Take the game out first. Saves stay still while it is in.";
        }
        Uri saves = chosen(false), sync = chosen(true);
        if (saves == null || sync == null) return "Choose the saves folder and the sync folder first.";
        if (folders.uses(saves.toString()) || folders.uses(sync.toString())) {
            return "Cartigan never writes into a ROMs folder. Pick the emulator's saves folder.";
        }
        File local = new File(cache, "local");
        File remote = new File(cache, "remote");
        try {
            wipe(cache);
            if (!local.mkdirs() || !remote.mkdirs()) throw new IOException("cache");
            pullTree(saves, local, 0);
            pullTree(sync, remote, 0);
            String message = Native.syncCache(local.getPath(), remote.getPath(), system, path, pull, push, Native.now());
            pushTree(local, saves, 0);
            pushTree(remote, sync, 0);
            wipe(cache);
            return message;
        } catch (IOException | RuntimeException problem) {
            wipe(cache);
            return "Saves couldn't be carried. Check the two folders.";
        }
    }

    private void pullTree(Uri tree, File into, int depth) throws IOException {
        if (depth > DEEP) return;
        String root = DocumentsContract.getTreeDocumentId(tree);
        pullFolder(tree, root, into, depth);
    }

    private void pullFolder(Uri tree, String folder, File into, int depth) throws IOException {
        Uri children = DocumentsContract.buildChildDocumentsUriUsingTree(tree, folder);
        String[] columns = {Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE};
        try (Cursor rows = resolver.query(children, columns, null, null, null)) {
            if (rows == null) throw new IOException("No listing");
            while (rows.moveToNext()) {
                String id = rows.getString(0), name = rows.getString(1);
                if (id == null || name == null || name.startsWith(".")) continue;
                if (Document.MIME_TYPE_DIR.equals(rows.getString(2))) {
                    File next = new File(into, name);
                    if (!next.mkdirs() && !next.isDirectory()) throw new IOException(name);
                    pullFolder(tree, id, next, depth + 1);
                } else if (keep(name)) {
                    Uri file = DocumentsContract.buildDocumentUriUsingTree(tree, id);
                    copyIn(file, new File(into, name));
                }
            }
        }
    }

    private void pushTree(File from, Uri tree, int depth) throws IOException {
        if (depth > DEEP || !from.isDirectory()) return;
        String root = depth == 0 ? DocumentsContract.getTreeDocumentId(tree) : null;
        pushFolder(from, tree, root, depth);
    }

    private void pushFolder(File from, Uri tree, String folderId, int depth) throws IOException {
        File[] files = from.listFiles();
        if (files == null) return;
        if (folderId == null) folderId = DocumentsContract.getTreeDocumentId(tree);
        for (File file : files) {
            if (file.isDirectory()) {
                String child = findOrCreate(tree, folderId, file.getName(), true);
                pushFolder(file, tree, child, depth + 1);
            } else if (keep(file.getName()) || file.getName().contains(".cartigan-bak-") || file.getName().contains(".conflict-")) {
                String child = findOrCreate(tree, folderId, file.getName(), false);
                copyOut(file, DocumentsContract.buildDocumentUriUsingTree(tree, child));
            }
        }
    }

    private String findOrCreate(Uri tree, String folder, String name, boolean directory) throws IOException {
        Uri children = DocumentsContract.buildChildDocumentsUriUsingTree(tree, folder);
        String[] columns = {Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME};
        try (Cursor rows = resolver.query(children, columns, null, null, null)) {
            if (rows != null) {
                while (rows.moveToNext()) {
                    if (name.equals(rows.getString(1))) return rows.getString(0);
                }
            }
        }
        Uri created = DocumentsContract.createDocument(
                resolver,
                DocumentsContract.buildDocumentUriUsingTree(tree, folder),
                directory ? Document.MIME_TYPE_DIR : "application/octet-stream",
                name);
        if (created == null) throw new IOException(name);
        return DocumentsContract.getDocumentId(created);
    }

    private void copyIn(Uri from, File to) throws IOException {
        try (InputStream in = resolver.openInputStream(from); OutputStream out = new FileOutputStream(to)) {
            if (in == null) throw new IOException(from.toString());
            byte[] buf = new byte[8192];
            for (int n; (n = in.read(buf)) > 0; ) out.write(buf, 0, n);
        }
    }

    private void copyOut(File from, Uri to) throws IOException {
        try (InputStream in = new FileInputStream(from); OutputStream out = resolver.openOutputStream(to, "wt")) {
            if (out == null) throw new IOException(to.toString());
            byte[] buf = new byte[8192];
            for (int n; (n = in.read(buf)) > 0; ) out.write(buf, 0, n);
        }
    }

    private static boolean keep(String name) {
        String lower = name.toLowerCase(Locale.ROOT);
        return lower.endsWith(".srm") || lower.endsWith(".sav") || lower.endsWith(".rtc")
                || lower.endsWith(".eep") || lower.endsWith(".fla") || lower.endsWith(".sra")
                || lower.endsWith(".mpk") || lower.endsWith(".nv") || lower.endsWith(".bkr")
                || lower.endsWith(".dsv") || lower.contains(".cartigan-bak-") || lower.contains(".conflict-");
    }

    private static void wipe(File folder) {
        File[] files = folder.listFiles();
        if (files == null) return;
        for (File file : files) {
            if (file.isDirectory()) wipe(file);
            file.delete();
        }
    }
}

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
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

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

    List<String> links() {
        List<String> found = new ArrayList<>();
        for (boolean sync : new boolean[] {false, true}) {
            Uri tree = chosen(sync);
            if (tree != null) found.add(tree.toString());
        }
        return found;
    }

    /** Keeps read and write access. ROM folders are refused. */
    boolean choose(boolean sync, Uri tree) {
        String link = tree.toString();
        if (overlapsRom(tree)) return false;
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
    synchronized String run(boolean pull, boolean push, String system, String path) {
        if (!Native.saveSync()) return null;
        if (Native.inConsole() && !(pull && !push)) {
            String current = Native.consolePath();
            String systemNow = Native.consoleSystem();
            // A swap may push the game that just left, once the new emulator has started.
            boolean same = path != null && path.equals(current) && system != null && system.equals(systemNow);
            if (path == null || path.isEmpty() || same) {
                return "Take the game out first. Saves stay still while it is in.";
            }
        }
        Uri saves = chosen(false), sync = chosen(true);
        if (saves == null || sync == null) return "Choose the saves folder and the sync folder first.";
        if (overlapsRom(saves) || overlapsRom(sync)) {
            return "Cartigan never writes into a ROMs folder. Pick the emulator's saves folder.";
        }
        File local = new File(cache, "local");
        File remote = new File(cache, "remote");
        try {
            wipe(cache);
            if (!local.mkdirs() || !remote.mkdirs()) throw new IOException("cache");
            pullTree(saves, local, 0);
            pullTree(sync, remote, 0);
            Map<String, String> beforeLocal = hashes(local);
            Map<String, String> beforeRemote = hashes(remote);
            String message = Native.syncCache(local.getPath(), remote.getPath(), system, path, pull, push, Native.now());
            if (message == null || message.startsWith("Saves couldn't")) {
                wipe(cache);
                return message == null ? "Saves couldn't be carried. Check the two folders." : message;
            }
            pushChanged(local, saves, beforeLocal);
            pushChanged(remote, sync, beforeRemote);
            if (!Native.commitSync()) throw new IOException("baseline");
            wipe(cache);
            return message;
        } catch (IOException | RuntimeException problem) {
            wipe(cache);
            return "Saves couldn't be carried. Check the two folders.";
        }
    }

    private boolean overlapsRom(Uri tree) {
        if (folders.uses(tree.toString())) return true;
        String id = DocumentsContract.getTreeDocumentId(tree);
        for (String link : folders.libraryLinks()) {
            Uri rom = Uri.parse(link);
            if (!tree.getAuthority().equals(rom.getAuthority())) continue;
            String other = DocumentsContract.getTreeDocumentId(rom);
            if (nested(id, other)) return true;
        }
        return false;
    }

    /**
     * Whether one document id holds the other, like "primary:" and "primary:Roms/GBA". A volume
     * root has nothing after its colon, so it holds every folder on that volume.
     */
    static boolean nested(String a, String b) {
        int colonA = a.indexOf(':');
        int colonB = b.indexOf(':');
        if (colonA < 0 || colonB < 0) {
            return a.equals(b) || a.startsWith(b + "/") || b.startsWith(a + "/");
        }
        if (!a.substring(0, colonA).equals(b.substring(0, colonB))) return false;
        String pathA = bare(a.substring(colonA + 1));
        String pathB = bare(b.substring(colonB + 1));
        return pathA.isEmpty() || pathB.isEmpty() || pathA.equals(pathB)
            || pathA.startsWith(pathB + "/") || pathB.startsWith(pathA + "/");
    }

    private static String bare(String path) {
        while (path.endsWith("/")) path = path.substring(0, path.length() - 1);
        return path;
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
            if (rows.getExtras().getBoolean(DocumentsContract.EXTRA_LOADING)) throw new IOException("Still loading");
            String problem = rows.getExtras().getString(DocumentsContract.EXTRA_ERROR);
            if (problem != null) throw new IOException(problem);
            while (rows.moveToNext()) {
                String id = rows.getString(0), name = rows.getString(1);
                if (id == null || !safe(name)) continue;
                if (Document.MIME_TYPE_DIR.equals(rows.getString(2))) {
                    File next = new File(into, name);
                    if (!inside(into, next)) throw new IOException(name);
                    if (!next.mkdirs() && !next.isDirectory()) throw new IOException(name);
                    pullFolder(tree, id, next, depth + 1);
                } else if (keep(name)) {
                    Uri file = DocumentsContract.buildDocumentUriUsingTree(tree, id);
                    File dest = new File(into, name);
                    if (!inside(into, dest)) throw new IOException(name);
                    copyIn(file, dest);
                }
            }
        }
    }

    private void pushChanged(File from, Uri tree, Map<String, String> before) throws IOException {
        pushChanged(from, tree, DocumentsContract.getTreeDocumentId(tree), "", before, 0);
    }

    private void pushChanged(File from, Uri tree, String folderId, String prefix, Map<String, String> before, int depth) throws IOException {
        if (depth > DEEP || !from.isDirectory()) return;
        File[] files = from.listFiles();
        if (files == null) return;
        for (File file : files) {
            String rel = prefix.isEmpty() ? file.getName() : prefix + "/" + file.getName();
            if (file.isDirectory()) {
                String child = findOrCreate(tree, folderId, file.getName(), true);
                pushChanged(file, tree, child, rel, before, depth + 1);
            } else if (keep(file.getName())) {
                String hash = hash(file);
                if (hash.equals(before.get(rel))) continue;
                String temp = file.getName() + ".cartigan-next";
                String child = findOrCreate(tree, folderId, temp, false);
                copyOut(file, DocumentsContract.buildDocumentUriUsingTree(tree, child));
                String existing = find(tree, folderId, file.getName());
                String held = null;
                if (existing != null) {
                    Uri moved = DocumentsContract.renameDocument(
                            resolver,
                            DocumentsContract.buildDocumentUriUsingTree(tree, existing),
                            file.getName() + ".cartigan-bak");
                    if (moved == null) throw new IOException(file.getName());
                    held = DocumentsContract.getDocumentId(moved);
                }
                Uri renamed = DocumentsContract.renameDocument(
                        resolver, DocumentsContract.buildDocumentUriUsingTree(tree, child), file.getName());
                if (renamed == null) {
                    if (held != null) {
                        DocumentsContract.renameDocument(
                                resolver, DocumentsContract.buildDocumentUriUsingTree(tree, held), file.getName());
                    }
                    throw new IOException(file.getName());
                }
                if (held != null) {
                    DocumentsContract.deleteDocument(resolver, DocumentsContract.buildDocumentUriUsingTree(tree, held));
                }
            }
        }
    }

    private Map<String, String> hashes(File root) throws IOException {
        Map<String, String> found = new HashMap<>();
        hashes(root, "", found, 0);
        return found;
    }

    private void hashes(File folder, String prefix, Map<String, String> found, int depth) throws IOException {
        if (depth > DEEP || !folder.isDirectory()) return;
        File[] files = folder.listFiles();
        if (files == null) return;
        for (File file : files) {
            String rel = prefix.isEmpty() ? file.getName() : prefix + "/" + file.getName();
            if (file.isDirectory()) hashes(file, rel, found, depth + 1);
            else if (keep(file.getName())) found.put(rel, hash(file));
        }
    }

    private static String hash(File file) throws IOException {
        try {
            MessageDigest digest = MessageDigest.getInstance("MD5");
            try (InputStream in = new FileInputStream(file)) {
                byte[] buf = new byte[8192];
                for (int n; (n = in.read(buf)) > 0; ) digest.update(buf, 0, n);
            }
            StringBuilder hex = new StringBuilder();
            for (byte part : digest.digest()) hex.append(String.format(Locale.ROOT, "%02x", part));
            return hex.toString();
        } catch (java.security.NoSuchAlgorithmException impossible) {
            throw new IOException(impossible);
        }
    }

    private String find(Uri tree, String folder, String name) {
        Uri children = DocumentsContract.buildChildDocumentsUriUsingTree(tree, folder);
        String[] columns = {Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME};
        try (Cursor rows = resolver.query(children, columns, null, null, null)) {
            if (rows != null) {
                while (rows.moveToNext()) {
                    if (name.equals(rows.getString(1))) return rows.getString(0);
                }
            }
        }
        return null;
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

    private static boolean safe(String name) {
        return name != null && !name.isEmpty() && !name.startsWith(".")
                && !name.contains("/") && !name.contains("\\") && !name.contains("..");
    }

    private static boolean inside(File folder, File file) throws IOException {
        String root = folder.getCanonicalPath();
        String path = file.getCanonicalPath();
        return path.equals(root) || path.startsWith(root + File.separator);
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

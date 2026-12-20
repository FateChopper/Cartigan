package dev.thor.home;

import android.app.Activity;
import android.content.ContentResolver;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.provider.DocumentsContract;
import android.provider.DocumentsContract.Document;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.Map;
import java.util.LinkedHashSet;
import java.util.Locale;
import java.util.Set;
import java.util.concurrent.Executor;
import java.util.function.BiConsumer;
import java.util.function.Supplier;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/** One-time, read-only import. Neither the tree nor a document URI enters the profile. */
final class PeanutFolder {
    private static final int REQUEST = 8391;
    private static final int MAX_BYTES = 512;
    private static final Pattern HEADER = Pattern.compile(
        "Peanuts Native (dev\\.nxnative\\.android(?:\\.[A-Za-z][A-Za-z0-9_]*)*)");
    private static final Pattern SUFFIX = Pattern.compile("\\[([a-fA-F0-9]{16})\\]$");
    private static final String[] COLUMNS = {Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME,
        Document.COLUMN_MIME_TYPE, Document.COLUMN_SIZE};

    private final Activity activity;
    private final Supplier<Object> profile;
    private final Executor worker;
    private final BiConsumer<String,String> emit;
    private volatile Request active;
    private Request picking;

    private static final class Request {
        final String token;
        final Object owner;
        final boolean includeFrontend;
        Request(String token, Object owner, boolean includeFrontend) {
            this.token = token;
            this.owner = owner;
            this.includeFrontend = includeFrontend;
        }
    }

    PeanutFolder(Activity activity, Supplier<Object> profile, Executor worker, BiConsumer<String,String> emit) {
        this.activity = activity;
        this.profile = profile;
        this.worker = worker;
        this.emit = emit;
    }

    void open(String token, boolean includeFrontend) {
        if (!token.matches("[0-9-]{1,48}")) return;
        Request request = new Request(token, profile.get(), includeFrontend);
        active = request;
        if (picking != null || request.owner == null) {
            finish(request, "error", new JSONObject());
            return;
        }
        picking = request;
        try {
            activity.startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE)
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION), REQUEST);
        } catch (RuntimeException unavailable) {
            picking = null;
            finish(request, "error", new JSONObject());
        }
    }

    void cancel(String token) {
        if (active != null && active.token.equals(token)) active = null;
    }

    void close() { active = picking = null; }

    boolean result(int code, int result, Intent data) {
        if (code != REQUEST) return false;
        Request request = picking;
        picking = null;
        if (request == null || request != active) return true;
        Uri tree = data == null ? null : data.getData();
        if (result != Activity.RESULT_OK) {
            finish(request, "cancel", new JSONObject());
        } else if (tree == null || !"content".equals(tree.getScheme()) || !DocumentsContract.isTreeUri(tree)
                || (data.getFlags() & Intent.FLAG_GRANT_READ_URI_PERMISSION) == 0) {
            finish(request, "error", new JSONObject());
        } else {
            worker.execute(() -> {
                if (active != request || request.owner != profile.get()) return;
                try {
                    JSONObject batch = scan(request, tree);
                    activity.runOnUiThread(() -> finish(request, "ok", batch));
                } catch (Exception unavailable) {
                    activity.runOnUiThread(() -> finish(request, "error", new JSONObject()));
                }
            });
        }
        return true;
    }

    private void finish(Request request, String status, JSONObject batch) {
        if (active != request) return;
        active = null;
        if (request.owner != profile.get() || activity.isDestroyed() || activity.isFinishing()) return;
        try {
            emit.accept("peanutFolder", batch.put("token", request.token).put("status", status).toString());
        } catch (JSONException impossible) { throw new AssertionError(impossible); }
    }

    // One budget across the chosen folder and any Frontend child. Never walk
    // arbitrary subtrees or read ROMs to diagnose a folder selection.
    private static final class Scan {
        final JSONArray entries = new JSONArray();
        final Map<String,JSONObject> seen = new HashMap<>();
        final Set<String> frontend = new LinkedHashSet<>();
        int rows, candidates, invalid, unreadable, duplicates, prepared, switchFiles;
        boolean limited, nested, extraFolders;

        JSONObject result() throws JSONException {
            return new JSONObject().put("entries", entries).put("limited", limited)
                .put("skipped", invalid + unreadable + duplicates).put("invalid", invalid)
                .put("unreadable", unreadable).put("duplicates", duplicates)
                .put("prepared", prepared).put("switchFiles", switchFiles).put("nested", nested);
        }
    }

    private JSONObject scan(Request request, Uri tree) throws IOException, JSONException {
        Scan batch = new Scan();
        String root = DocumentsContract.getTreeDocumentId(tree);
        readFolder(request, tree, root, batch, true);
        // Preserve the direct-only default when exports exist at both levels.
        // Include both only when the user expressly requests a fresh picker.
        if (batch.entries.length() == 0 || request.includeFrontend) {
            for (String child : batch.frontend) {
                if (batch.limited || active != request || request.owner != profile.get()) break;
                batch.nested = true;
                try {
                    readFolder(request, tree, child, batch, false);
                } catch (IOException | RuntimeException denied) {
                    batch.unreadable++;
                }
            }
        }
        if (batch.nested && batch.extraFolders) batch.limited = true;
        return batch.result().put("moreFrontend", !batch.nested && !batch.frontend.isEmpty() && !batch.limited);
    }

    private void readFolder(Request request, Uri tree, String folder, Scan batch, boolean root)
            throws IOException, JSONException {
        Uri children = DocumentsContract.buildChildDocumentsUriUsingTree(tree, folder);
        ContentResolver resolver = activity.getContentResolver();
        try (Cursor cursor = resolver.query(children, COLUMNS, null, null, null)) {
            if (cursor == null || cursor.getExtras().getBoolean(DocumentsContract.EXTRA_LOADING)
                    || cursor.getExtras().containsKey(DocumentsContract.EXTRA_ERROR)) throw new IOException();
            while (active == request && request.owner == profile.get() && cursor.moveToNext()) {
                if (++batch.rows > 8192) { batch.limited = true; break; }
                String file = cursor.getString(1);
                if (file == null) continue;
                if (Document.MIME_TYPE_DIR.equals(cursor.getString(2))) {
                    if (root && "Frontend".equalsIgnoreCase(file.trim())) {
                        String child = cursor.getString(0);
                        if (child != null && !child.isEmpty() && !child.equals(folder)) {
                            if (batch.frontend.size() < 8) batch.frontend.add(child);
                            else if (!batch.frontend.contains(child)) batch.extraFolders = true;
                        }
                    }
                    continue;
                }
                String lower = file.toLowerCase(Locale.ROOT);
                if (lower.endsWith(".nup")) batch.prepared++;
                if (lower.endsWith(".xci") || lower.endsWith(".nsp") || lower.endsWith(".nro")) batch.switchFiles++;
                if (!lower.endsWith(".nutshell")) continue;
                if (++batch.candidates > 1024 || batch.entries.length() >= 512) {
                    batch.limited = true;
                    break;
                }
                String doc = cursor.getString(0);
                if (doc == null || doc.isEmpty() || file.length() > 300
                        || (!cursor.isNull(3) && cursor.getLong(3) > MAX_BYTES)) {
                    batch.invalid++;
                    continue;
                }
                JSONObject item;
                try (InputStream in = resolver.openInputStream(DocumentsContract.buildDocumentUriUsingTree(tree, doc))) {
                    if (in == null) { batch.unreadable++; continue; }
                    item = parse(file, in);
                } catch (IOException | RuntimeException unreadable) {
                    batch.unreadable++;
                    continue;
                }
                if (item == null) { batch.invalid++; continue; }
                JSONObject first = batch.seen.putIfAbsent(item.getString("id"), item);
                if (first == null) batch.entries.put(item);
                else {
                    batch.duplicates++;
                    if (!first.getString("pkg").equals(item.getString("pkg")))
                        first.put("buildConflict", true);
                }
            }
        }
    }

    // Peanuts' Frontend entries have a package header and a title ID. Renames
    // can remove the bracketed ID. A conflicting ID is never safe to route.
    static JSONObject parse(String file, InputStream in) throws IOException, JSONException {
        byte[] bytes = new byte[MAX_BYTES + 1];
        int n = 0, count;
        while (n < bytes.length && (count = in.read(bytes, n, bytes.length - n)) > 0) n += count;
        if (n > MAX_BYTES) return null;
        String text = new String(bytes, 0, n, StandardCharsets.UTF_8).replace("\r\n", "\n");
        if (text.startsWith("\ufeff")) text = text.substring(1);
        if (text.endsWith("\n")) text = text.substring(0, text.length() - 1);
        String[] lines = text.split("\n", -1);
        Matcher header = HEADER.matcher(lines[0]);
        if (lines.length > 2 || !header.matches() || header.group(1).length() > 160) return null;

        String name = file.substring(0, file.length() - ".nutshell".length()).trim();
        Matcher suffix = SUFFIX.matcher(name);
        String id = lines.length == 2 ? lines[1] : "";
        if (suffix.find()) {
            if (!id.isEmpty() && !suffix.group(1).equalsIgnoreCase(id)) return null;
            id = suffix.group(1);
            name = name.substring(0, suffix.start()).trim();
        }
        if (!id.matches("[a-fA-F0-9]{16}") || name.isEmpty() || name.matches("(?s).*[\\p{Cntrl}/\\\\].*")) return null;
        if (name.length() > 80) name = name.substring(0, Character.isHighSurrogate(name.charAt(79)) ? 79 : 80);
        return new JSONObject().put("name", name).put("id", id.toUpperCase(Locale.ROOT)).put("pkg", header.group(1));
    }
}

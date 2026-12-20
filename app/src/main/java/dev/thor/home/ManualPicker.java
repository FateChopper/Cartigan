package dev.thor.home;

import android.app.Activity;
import android.content.Intent;
import android.net.Uri;
import org.json.JSONException;
import org.json.JSONObject;

import java.util.concurrent.Executor;
import java.util.function.BiConsumer;
import java.util.function.IntSupplier;
import java.util.function.Supplier;

/** Local document picker. Never send the selected URI or private file name to the WebView. */
final class ManualPicker {
    private static final int REQUEST = 8392;
    private static final String CHANGED = "Library changed. Select the title again.";
    private final Activity activity;
    private final Storage storage;
    private final ManualStore store;
    private final Executor worker;
    private final BiConsumer<String,String> emit;
    private final IntSupplier session;
    private volatile Request active;
    private Request picking, waitingStatus;

    private final class Request {
        final String id, system, ticket, key;
        final Object owner, index;
        final int origin;

        Request(JSONObject data, int origin) {
            this.origin = origin;
            id = data.optString("id");
            system = data.optString("system");
            ticket = data.optString("ticket");
            owner = storage.profileIdentity();
            index = androidApp() ? null : storage.manualIndex();
            key = storage.notebookKey(system, id);
        }

        boolean androidApp() { return "Android".equals(system); }

        boolean live() {
            return origin > 0 && origin == session.getAsInt() && owner == storage.profileIdentity()
                    && !activity.isFinishing() && !activity.isDestroyed();
        }

        boolean current() {
            return active == this && live() && (androidApp() || index == storage.manualIndex());
        }

        boolean installed() {
            return activity.getPackageManager().getLaunchIntentForPackage(id) != null;
        }

        boolean matches(String source) {
            if (owner == null || key == null) return false;
            if (androidApp()) return id.equals(source) && installed();
            return index != null && storage.manualRom(id, system, source) && index == storage.manualIndex();
        }

        void reply(String message, boolean busy, boolean valid) {
            if (!live()) return;
            try {
                emit.accept("manual", new JSONObject().put("id", id).put("system", system)
                        .put("ticket", ticket).put("message", message).put("busy", busy)
                        .put("attached", valid && ManualStore.uri(activity, key) != null).toString());
            } catch (JSONException impossible) { throw new AssertionError(impossible); }
        }
    }

    ManualPicker(Activity activity, Storage storage, Executor worker,
                 BiConsumer<String,String> emit, IntSupplier session) {
        this.activity = activity;
        this.storage = storage;
        this.worker = worker;
        this.emit = emit;
        this.session = session;
        store = new ManualStore(activity);
    }

    void command(JSONObject data, int origin, boolean interactive) {
        Request request = new Request(data, origin);
        if (!request.live() || !request.ticket.matches("[0-9]{1,20}-[0-9]{1,20}")
                || !request.id.matches("[A-Za-z0-9._-]{1,255}")
                || !request.system.matches("[\\p{L}0-9 &.-]{1,64}")) return;
        String action = data.optString("value");
        try {
            if (!request.matches(data.optString("uri"))) {
                request.reply(CHANGED, false, false);
            } else if ("status".equals(action)) {
                // Reopening this menu during a slow import creates a new ticket.
                // Keep the latest one up to date without starting a second copy.
                if (active != null && request.key.equals(active.key) && active.current()) {
                    if (waitingStatus != null) waitingStatus.reply("", false, true);
                    waitingStatus = request;
                    request.reply("Updating the manual…", true, true);
                } else {
                    request.reply("", false, true);
                }
            } else if (!interactive || active != null || picking != null) {
                request.reply("Wait for Home to resume and try again.", false, true);
            } else if ("remove".equals(action)) {
                active = request;
                submit(request, "Removing the manual…", () -> store.remove(request.key, request::current));
            } else if ("choose".equals(action)) {
                active = picking = request;
                activity.startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT)
                        .addCategory(Intent.CATEGORY_OPENABLE).setType("application/pdf")
                        .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION), REQUEST);
            } else {
                request.reply("Choose a manual action.", false, true);
            }
        } catch (RuntimeException unavailable) {
            if (request == picking) picking = null;
            if (request == active) active = null;
            request.reply("Couldn’t open the manual action.", false, false);
        }
    }

    // Keep an outstanding picker slot reserved until Android delivers its result.
    // Otherwise an old profile's selection could be applied to a newer request.
    void reset() { active = waitingStatus = null; }

    boolean result(int code, int result, Intent data) {
        if (code != REQUEST) return false;
        Request request = picking;
        picking = null;
        if (request == null || request != active) return true;
        try {
            if (!request.current()) {
                finish(request, CHANGED);
            } else if (result != Activity.RESULT_OK) {
                finish(request, "Selection canceled.");
            } else {
                Uri document = data == null ? null : data.getData();
                if (document == null || !"content".equals(document.getScheme())
                        || (data.getFlags() & Intent.FLAG_GRANT_READ_URI_PERMISSION) == 0) {
                    finish(request, "Choose a readable PDF from Files.");
                } else {
                    submit(request, "Checking the PDF…",
                            () -> store.copy(request.key, document, request::current));
                }
            }
        } catch (RuntimeException unavailable) {
            finish(request, "Couldn’t read the selected file.");
        }
        return true;
    }

    private void submit(Request request, String progress, Supplier<String> operation) {
        request.reply(progress, true, true);
        try {
            worker.execute(() -> {
                String message;
                try {
                    boolean valid = request.current() && (!request.androidApp() || request.installed());
                    message = valid ? operation.get() : CHANGED;
                } catch (RuntimeException failure) {
                    message = "Couldn’t update the manual.";
                }
                String result = message;
                activity.runOnUiThread(() -> finish(request, result));
            });
        } catch (RuntimeException rejected) {
            finish(request, "Couldn’t update the manual. Try again.");
        }
    }

    private void finish(Request request, String message) {
        if (request != active) return;
        boolean valid = request.current();
        Request latest = waitingStatus;
        reset();
        request.reply(valid ? message : CHANGED, false, valid);
        if (latest != null) latest.reply(valid ? message : CHANGED, false, valid);
    }
}

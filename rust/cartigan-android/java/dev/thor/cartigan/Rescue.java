package dev.thor.cartigan;

import android.annotation.SuppressLint;
import android.app.Activity;
import android.app.ActivityManager;
import android.app.ApplicationExitInfo;
import android.app.Presentation;
import android.app.role.RoleManager;
import android.content.ActivityNotFoundException;
import android.content.Context;
import android.content.Intent;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.RectF;
import android.hardware.display.DisplayManager;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.Process;
import android.provider.Settings;
import android.view.Display;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.Window;
import android.view.WindowManager;
import java.io.File;
import java.io.IOException;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;
import java.time.LocalDate;
import java.time.format.DateTimeFormatter;
import java.time.format.FormatStyle;
import java.util.ArrayList;
import java.util.List;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * The way out when Cartigan can't start. It runs in a process of its own and never touches the Rust
 * library or its drawing, because either may be what is broken. See Starts.java.
 */
public final class Rescue extends Activity implements DisplayManager.DisplayListener {
    private static final int SAVE_REPORT = 1;
    private record Choice(String name, String about, Runnable act) {}

    private final List<Choice> choices = new ArrayList<>();
    private final List<Page> pages = new ArrayList<>();
    private Look look;
    private Presentation second;
    private int chosen;
    private boolean stopped = true;
    /** What the last choice did. */
    private String said = "";

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        look = new Look(this);
        choices.add(new Choice("Open Cartigan", "Try once more. If it closes again, this page comes back.", this::open));
        File kept = kept();
        if (kept != null) {
            choices.add(new Choice("Go back to before the update", "Choices, notes and play time of " + day(kept) + ". Settings can undo it.", () -> replace(kept)));
        }
        if (file("prefs.json").exists()) {
            choices.add(new Choice("Start with fresh choices", "Notes and play time start over too. Settings can undo it.", () -> replace(null)));
        }
        if (file("library.json").exists()) {
            choices.add(new Choice("Read all games again", "Makes a new list from your folders. Your game files stay as they are.", this::reread));
        }
        choices.add(new Choice("Save a report", "What went wrong, without names of games or accounts.", this::report));
        choices.add(new Choice("Choose another Home app", "Opens the page of Android for that.", () -> show(new Intent(Settings.ACTION_HOME_SETTINGS))));
        choices.add(new Choice("Android's page for Cartigan", "To uninstall it, or to see its storage.",
                () -> show(new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", getPackageName(), null)))));

        Displays.manager(this).registerDisplayListener(this, new Handler(Looper.getMainLooper()));
    }

    @Override protected void onStart() {
        super.onStart();
        arrange();
    }

    /** Another app is in front, and its lower half may need that screen. */
    @Override protected void onStop() {
        closeSecond();
        super.onStop();
        stopped = true;
    }

    private void arrange() {
        stopped = false;
        closeSecond();
        pages.clear();
        Display other = Displays.other(this);
        boolean two = other != null && openSecond(other);
        Page own = new Page(this, two ? Displays.isLower(this, getWindowManager().getDefaultDisplay()) ? Page.LIST : Page.TEXT : Page.BOTH);
        pages.add(own);
        setContentView(own);
        immersive(getWindow());
    }

    private void closeSecond() {
        if (second != null) second.dismiss();
        second = null;
    }

    @Override public void onDisplayAdded(int id) { follow(); }
    @Override public void onDisplayRemoved(int id) { follow(); }
    @Override public void onDisplayChanged(int id) { follow(); }

    private void follow() {
        if (stopped || isFinishing()) return;
        if ((Displays.other(this) != null) != (second != null && second.isShowing())) arrange();
    }

    private boolean openSecond(Display display) {
        Presentation window = new Presentation(this, display);
        window.setCancelable(false);
        Page page = new Page(window.getContext(), Displays.isLower(this, display) ? Page.LIST : Page.TEXT);
        window.setContentView(page);
        Displays.underKeyboards(window.getWindow());
        try {
            window.show();
        } catch (WindowManager.InvalidDisplayException | WindowManager.BadTokenException | SecurityException refused) {
            return false;
        }
        immersive(window.getWindow());
        second = window;
        pages.add(page);
        return true;
    }

    private static void immersive(Window window) {
        window.getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_FULLSCREEN
                | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
    }

    @Override public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        if (focused) immersive(getWindow());
    }

    @Override protected void onDestroy() {
        Displays.manager(this).unregisterDisplayListener(this);
        closeSecond();
        super.onDestroy();
    }

    private void draw() { for (Page page : pages) page.invalidate(); }

    private void say(String text) {
        said = text;
        draw();
    }

    // Choices -----------------------------------------------------------------------------------

    private File file(String name) { return new File(getFilesDir(), name); }

    /** The choices from before the last update, as files.rs keeps them: day-version.json. */
    private File kept() {
        File[] all = file("before-updates").listFiles();
        File best = null;
        long latest = -1;
        for (File one : all == null ? new File[0] : all) {
            String name = one.getName();
            int dash = name.lastIndexOf('-');
            if (dash < 1 || !name.endsWith(".json")) continue;
            try {
                Long.parseLong(name.substring(0, dash));
                long version = Long.parseLong(name.substring(dash + 1, name.length() - 5));
                if (version > latest) {
                    latest = version;
                    best = one;
                }
            } catch (NumberFormatException other) {
                // Not one of them.
            }
        }
        return best;
    }

    private static String day(File kept) {
        String name = kept.getName();
        long day = Long.parseLong(name.substring(0, name.lastIndexOf('-')));
        return LocalDate.ofEpochDay(day).format(DateTimeFormatter.ofLocalizedDate(FormatStyle.LONG));
    }

    /** The rest of Cartigan may still run for the keyboard or the AYN button, and would write over the files. */
    private void stopRest() {
        List<ActivityManager.RunningAppProcessInfo> all = getSystemService(ActivityManager.class).getRunningAppProcesses();
        if (all == null) return;
        for (ActivityManager.RunningAppProcessInfo one : all) if (one.processName.equals(getPackageName())) Process.killProcess(one.pid);
    }

    /** The other choices, with what isn't one: the game that runs, and how the Thor was set before it. See take_over in library.rs. */
    private static String carried(File kept, File now) throws IOException {
        JSONObject from = parsed(now), to = kept == null ? new JSONObject() : parsed(kept);
        try {
            // A waiting game may be what is broken, so fresh choices go without it.
            to.put("session", kept == null || !from.has("session") ? JSONObject.NULL : from.get("session"));
            to.put("usualSpeed", from.has("usualSpeed") ? from.get("usualSpeed") : JSONObject.NULL);
        } catch (JSONException never) {
            throw new IOException(never);
        }
        return to.toString();
    }

    private static JSONObject parsed(File file) throws IOException {
        if (!file.exists()) return new JSONObject();
        try {
            return new JSONObject(new String(Files.readAllBytes(file.toPath()), StandardCharsets.UTF_8));
        } catch (JSONException damaged) {
            return new JSONObject();
        }
    }

    /** Cartigan starts with other choices, or with none. Those of now stay where its settings find them. */
    private void replace(File kept) {
        stopRest();
        File now = file("prefs.json"), next = file("prefs.json.rescue");
        try {
            Files.write(next.toPath(), carried(kept, now).getBytes(StandardCharsets.UTF_8));
            // Even an update keeps the way back then, because it may be what helps. A second try here
            // keeps the choices from before the first one.
            boolean first = file("rescued").createNewFile() || !file("prefs.before-going-back.json").exists();
            String place = first ? "prefs.before-going-back.json" : "prefs.replaced.json";
            if (now.exists()) Files.move(now.toPath(), file(place).toPath(), StandardCopyOption.REPLACE_EXISTING);
            Files.move(next.toPath(), now.toPath(), StandardCopyOption.REPLACE_EXISTING);
            // It belongs to the choices before. Cartigan writes a new one when it starts.
            Files.deleteIfExists(file("over.json").toPath());
        } catch (IOException | RuntimeException full) {
            say("That didn't work. The storage may be full.");
            return;
        }
        open();
    }

    private void reread() {
        stopRest();
        // HomeActivity makes a new one, because this counts as a first start.
        if (file("library.json").renameTo(file("library.before-rescue.json"))) {
            Starts.afresh(this);
            home();
        } else say("That didn't work. The storage may be full.");
    }

    private void open() {
        stopRest();
        Starts.again(this);
        home();
    }

    private void home() {
        Intent open = new Intent(Intent.ACTION_MAIN).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        // The same way as the Home button, if that leads to Cartigan.
        if (getSystemService(RoleManager.class).isRoleHeld(RoleManager.ROLE_HOME)) open.addCategory(Intent.CATEGORY_HOME);
        else open.setClass(this, HomeActivity.class).addCategory(Intent.CATEGORY_LAUNCHER);
        startActivity(open);
        finish();
    }

    private void show(Intent page) {
        try {
            startActivity(page);
        } catch (ActivityNotFoundException | SecurityException missing) {
            say("This device has no such page.");
        }
    }

    // The report --------------------------------------------------------------------------------

    @SuppressWarnings("deprecation")
    private void report() {
        Intent page = new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("text/plain")
                .putExtra(Intent.EXTRA_TITLE, "Cartigan start report.txt");
        try {
            startActivityForResult(page, SAVE_REPORT);
        } catch (ActivityNotFoundException missing) {
            say("This device has no app for saving files.");
        }
    }

    @Override protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        if (request != SAVE_REPORT || result != RESULT_OK || data == null || data.getData() == null) return;
        try (OutputStream out = getContentResolver().openOutputStream(data.getData(), "wt")) {
            if (out == null) throw new IOException("No file");
            out.write(text().getBytes(StandardCharsets.UTF_8));
            say("The report is saved.");
        } catch (IOException | RuntimeException problem) {
            say("The report couldn't be saved. Try another place.");
        }
    }

    private String text() {
        StringBuilder text = new StringBuilder("Cartigan start report\n\nCartigan: ").append(Device.version(this))
                .append("\nDevice: ").append(Build.MANUFACTURER).append(' ').append(Build.MODEL)
                .append("\nFirmware: ").append(Build.DISPLAY).append(", Android ").append(Build.VERSION.RELEASE).append('\n');
        if (Build.VERSION.SDK_INT >= 30) {
            text.append("\nHow Cartigan ended lately:\n");
            for (ApplicationExitInfo end : getSystemService(ActivityManager.class).getHistoricalProcessExitReasons(null, 0, 12)) {
                text.append("  ").append(java.time.Instant.ofEpochMilli(end.getTimestamp()).truncatedTo(java.time.temporal.ChronoUnit.SECONDS))
                        .append(' ').append(end.getProcessName().replace(getPackageName(), "Cartigan")).append(": ").append(reason(end.getReason()))
                        .append(", status ").append(end.getStatus()).append(", ").append(end.getPss() / 1024).append(" MB\n");
            }
        }
        part(text, "The last crash", Starts.crash(this));
        part(text, "The last problem inside", new File(getNoBackupFilesDir(), "problem.txt"));
        return text.toString();
    }

    private static void part(StringBuilder text, String name, File file) {
        try {
            String found = new String(Files.readAllBytes(file.toPath()), StandardCharsets.UTF_8);
            text.append('\n').append(name).append(", ").append(java.time.Instant.ofEpochMilli(file.lastModified()).truncatedTo(java.time.temporal.ChronoUnit.SECONDS)).append(":\n").append(found).append('\n');
        } catch (IOException none) {
            // It never happened.
        }
    }

    private static String reason(int reason) {
        return switch (reason) {
            case ApplicationExitInfo.REASON_CRASH -> "crash";
            case ApplicationExitInfo.REASON_CRASH_NATIVE -> "crash in the library";
            case ApplicationExitInfo.REASON_ANR -> "stopped answering";
            case ApplicationExitInfo.REASON_LOW_MEMORY -> "memory was needed";
            case ApplicationExitInfo.REASON_SIGNALED -> "ended by a signal";
            case ApplicationExitInfo.REASON_INITIALIZATION_FAILURE -> "couldn't begin";
            case ApplicationExitInfo.REASON_USER_REQUESTED -> "ended by the player or an update";
            default -> "reason " + reason;
        };
    }

    // Buttons -----------------------------------------------------------------------------------

    @Override public boolean onKeyDown(int code, KeyEvent event) {
        switch (code) {
            case KeyEvent.KEYCODE_DPAD_UP -> chosen = Math.max(0, chosen - 1);
            case KeyEvent.KEYCODE_DPAD_DOWN -> chosen = Math.min(choices.size() - 1, chosen + 1);
            case KeyEvent.KEYCODE_BUTTON_A, KeyEvent.KEYCODE_DPAD_CENTER, KeyEvent.KEYCODE_ENTER -> {
                if (event.getRepeatCount() == 0) choices.get(chosen).act.run();
            }
            case KeyEvent.KEYCODE_BUTTON_B, KeyEvent.KEYCODE_BACK -> { }
            default -> { return super.onKeyDown(code, event); }
        }
        draw();
        return true;
    }

    /** One screen of the page. The upper one says what happened, and the lower one has the choices. */
    @SuppressLint("ViewConstructor")
    private final class Page extends View {
        static final int TEXT = 0, LIST = 1, BOTH = 2;
        private final int part;
        private final RectF rect = new RectF();
        private float top, step, left, right;
        private int pressed = -1;

        Page(Context context, int part) {
            super(context);
            this.part = part;
            setContentDescription("Cartigan couldn't start");
        }

        @Override protected void onDraw(Canvas canvas) {
            float w = getWidth(), h = getHeight(), u = Math.min(w / 620, h / 540);
            rect.set(0, 0, w, h);
            look.gradient(canvas, rect, 0, look.sky, look.ground);
            boolean wide = part == BOTH && w > h;
            if (part != LIST) words(canvas, wide ? 0.4f * w : w, part == BOTH && !wide ? 0.3f * h : h, u);
            if (part == TEXT) return;
            left = wide ? 0.4f * w : 0.5f * w - 290 * u;
            right = wide ? w - 24 * u : 0.5f * w + 290 * u;
            float from = part == BOTH && !wide ? 0.3f * h : 0;
            step = Math.min(72 * u, (h - from - 24 * u) / choices.size());
            top = from + (h - from - step * choices.size()) / 2;
            for (int i = 0; i < choices.size(); i++) {
                Choice choice = choices.get(i);
                rect.set(left, top + i * step + 4 * u, right, top + (i + 1) * step - 4 * u);
                boolean on = i == chosen;
                look.cap(canvas, rect, 18 * u, on ? look.accent : 0, on, i == pressed ? 1 : 0, u);
                float x = left + 22 * u, room = right - left - 44 * u, y = rect.centerY();
                look.text(canvas, choice.name, x, y - 11 * u, 21 * u, room, on ? look.onAccent : look.ink, Paint.Align.LEFT);
                look.text(canvas, choice.about, x, y + 14 * u, 15 * u, room, on ? look.onAccent : look.muted, Paint.Align.LEFT);
            }
        }

        private void words(Canvas canvas, float w, float h, float u) {
            float x = w / 2, y = h / 2, room = w - 48 * u;
            look.text(canvas, "Cartigan couldn't start", x, y - 52 * u, 36 * u, room, look.ink, Paint.Align.CENTER);
            look.text(canvas, "It closed again and again, or its screens stayed dark.", x, y - 6 * u, 20 * u, room, look.muted, Paint.Align.CENTER);
            look.text(canvas, "Your games and saves are safe.", x, y + 22 * u, 20 * u, room, look.muted, Paint.Align.CENTER);
            if (!said.isEmpty()) look.text(canvas, said, x, y + 74 * u, 20 * u, room, look.accent, Paint.Align.CENTER);
        }

        @SuppressLint("ClickableViewAccessibility")
        @Override public boolean onTouchEvent(MotionEvent event) {
            if (part == TEXT) return false;
            boolean inside = event.getX() >= left && event.getX() <= right && event.getY() >= top;
            int at = inside ? (int) ((event.getY() - top) / step) : -1;
            if (at >= choices.size()) at = -1;
            switch (event.getActionMasked()) {
                case MotionEvent.ACTION_DOWN -> {
                    pressed = at;
                    if (at >= 0) chosen = at;
                }
                case MotionEvent.ACTION_MOVE -> {
                    if (at != pressed) pressed = -1;
                }
                case MotionEvent.ACTION_UP -> {
                    int done = at == pressed ? at : -1;
                    pressed = -1;
                    if (done >= 0) choices.get(done).act.run();
                }
                default -> pressed = -1;
            }
            Rescue.this.draw();
            return true;
        }
    }
}

package dev.thor.home;

import android.app.Activity;
import android.graphics.Bitmap;
import android.graphics.Color;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.view.Display;
import android.view.PixelCopy;
import android.view.View;
import java.util.Locale;
import java.util.function.BiConsumer;

/** Reads only Cartigan's own physical upper window, wherever the two WebViews are routed. */
final class ScreenPalette {
    private final Activity host;
    private final StickLights sticks;
    private final BiConsumer<String, String> event;
    private final Handler handler = new Handler(Looper.getMainLooper());
    private final Bitmap tile = Bitmap.createBitmap(32, 18, Bitmap.Config.ARGB_8888);
    private final Runnable next = this::sample;
    private boolean foreground, enabled, active, blocked, eco, single;
    private boolean preview, queued, pending;
    private int generation, failures, level = 40, lastLeft, lastRight;
    private long lastRequest = -1000;
    private String region = "Accents";
    private String status = "";

    ScreenPalette(Activity host, BiConsumer<String, String> event) {
        this.host = host;
        this.event = event;
        sticks = new StickLights(host, () -> fail("Preview only · Controller lights disconnected"));
    }

    private void report(String value) {
        if (value.equals(status)) return;
        status = value;
        event.accept("lightStatus", value);
    }

    void mode(boolean on, int amount, boolean saver, boolean check, boolean shared, String source) {
        boolean turnedOff = enabled && !on;
        if (!on || enabled != on) stop();
        enabled = on;
        level = Math.max(5, Math.min(100, amount));
        eco = saver;
        single = shared;
        region = source;
        blocked = false;
        preview |= check;
        failures = 0;
        if (turnedOff) report("Lights off");
        refresh();
    }

    void resume() {
        foreground = true;
        blocked = false;
        refresh();
    }

    void pause() {
        foreground = false;
        stop();
    }

    void blur() { stop(); }

    private void stop() {
        generation++;
        handler.removeCallbacks(next);
        queued = preview = false;
        failures = lastLeft = lastRight = 0;
        if (active) sticks.stop();
        active = false;
        // An outstanding PixelCopy still owns tile until its callback. Never reuse it early.
    }

    private void fail(String message) {
        stop();
        blocked = true;
        report(message);
    }

    private boolean visible() {
        if (!foreground || !host.hasWindowFocus() || host.isFinishing() || host.isDestroyed()) return false;
        View root = host.getWindow().peekDecorView();
        if (root == null || !root.isShown() || root.getWindowVisibility() != View.VISIBLE) return false;
        Display display = root.getDisplay();
        return display != null && display.isValid() && display.getDisplayId() == Display.DEFAULT_DISPLAY
                && display.getState() == Display.STATE_ON;
    }

    void refresh() {
        if (!enabled && !preview) return;
        if (!visible()) {
            if (active) stop();
            return;
        }
        if (enabled && !active && !blocked) {
            String reason = sticks.start();
            active = reason.isEmpty();
            blocked = !active;
            if (!active) report(reason);
        }
        if ((!active && !preview) || pending || queued) return;
        // Navigation events may be much faster than the sampling cadence. Never postpone
        // a queued sample or issue multiple copies for one frame.
        long interval = eco ? 800 : 200;
        long remaining = lastRequest + interval - SystemClock.uptimeMillis();
        queued = handler.postDelayed(next, Math.max(0, remaining));
    }

    private void sample() {
        queued = false;
        if (pending || (!active && !preview)) return;
        if (!visible()) { stop(); return; }
        long now = SystemClock.uptimeMillis();
        if (now < lastRequest + (eco ? 800 : 200)) { refresh(); return; }
        lastRequest = now;
        pending = true;
        int ticket = generation;
        try {
            PixelCopy.request(host.getWindow(), tile, result -> complete(ticket, result), handler);
        } catch (RuntimeException unavailable) {
            complete(ticket, PixelCopy.ERROR_UNKNOWN);
        }
    }

    private void complete(int ticket, int result) {
        pending = false;
        if (ticket != generation) { refresh(); return; }
        if (!visible()) { stop(); return; }
        if (result != PixelCopy.SUCCESS) {
            if (++failures >= 3 || !active) fail("Top screen unavailable · Try again");
            else refresh();
            return;
        }
        failures = 0;
        int left = tint(0), right = tint(16);
        if (single) left = right = blend(left, right);
        if (active) {
            int a = smooth(lastLeft, left), b = single ? a : smooth(lastRight, right);
            if (a != lastLeft || b != lastRight) {
                sticks.colors(a, b);
                lastLeft = a;
                lastRight = b;
            }
            report("Following the top screen");
        }
        // Only a user-requested color check crosses the JS bridge. No frame data leaves.
        if (preview) {
            preview = false;
            event.accept("palette", String.format(Locale.ROOT, "#%06x,#%06x",
                    left & 0xffffff, right & 0xffffff));
        }
        refresh();
    }

    private static int blend(int a, int b) {
        return Color.rgb((Color.red(a) + Color.red(b)) / 2,
                (Color.green(a) + Color.green(b)) / 2, (Color.blue(a) + Color.blue(b)) / 2);
    }

    private static int smooth(int previous, int target) {
        if (previous == 0) return target;
        int delta = Math.max(Math.abs(Color.red(previous) - Color.red(target)),
                Math.max(Math.abs(Color.green(previous) - Color.green(target)),
                         Math.abs(Color.blue(previous) - Color.blue(target))));
        if (delta < 2) return previous;
        return delta <= 6 ? target : blend(previous, target);
    }

    private int tint(int x0) {
        long red = 0, green = 0, blue = 0, total = 0;
        // Exclude the status bar and captions. The two eight-column strips can
        // follow either the central artwork or the moving wallpaper at the sides.
        boolean art = "Artwork".equals(region), edges = "Edges".equals(region);
        boolean scene = "Scene".equals(region);
        int start = x0 + ((art && x0 == 0) || (edges && x0 == 16) ? 8 : 0);
        int end = start + (art || edges ? 8 : 16);
        for (int y = 2; y < 16; y++) for (int x = start; x < end; x++) {
            int color = tile.getPixel(x, y);
            int r = Color.red(color), g = Color.green(color), b = Color.blue(color);
            int range = Math.max(r, Math.max(g, b)) - Math.min(r, Math.min(g, b));
            int weight = scene ? 1 : 4 + range * range;
            red += r * (long) weight;
            green += g * (long) weight;
            blue += b * (long) weight;
            total += weight;
        }
        return Color.rgb((int) (red * level / (100 * total)),
                (int) (green * level / (100 * total)), (int) (blue * level / (100 * total)));
    }
}

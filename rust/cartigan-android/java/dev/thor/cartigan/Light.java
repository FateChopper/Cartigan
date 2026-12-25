package dev.thor.cartigan;

import android.content.Context;
import android.content.SharedPreferences;
import android.database.ContentObserver;
import android.graphics.PixelFormat;
import android.hardware.display.DisplayManager;
import android.os.Handler;
import android.os.Looper;
import android.provider.Settings;
import android.view.Display;
import android.view.View;
import android.view.Window;
import android.view.WindowManager;
import java.util.ArrayList;
import java.util.List;

/**
 * One brightness for both screens. Android's own setting is only sure to reach the main screen. A
 * window can ask for a brightness too, and up to Android 13 that counts for every built-in screen.
 * Later ones ask each screen, so there is a window on each. They are one clear dot that nobody can
 * touch. While the AYN button's service runs they stay in every app, and otherwise the windows of
 * Cartigan do it. Everything here runs on the main thread.
 */
final class Light implements DisplayManager.DisplayListener {
    private static Light running;
    private final Context service;
    private final List<View> dots = new ArrayList<>();
    private final ContentObserver changed;

    /** For as long as the service runs. */
    Light(Context service) {
        this.service = service;
        running = this;
        changed = watch(service, this::follow);
        Displays.manager(service).registerDisplayListener(this, new Handler(Looper.getMainLooper()));
        place();
    }

    void close() {
        if (running == this) running = null;
        unwatch(service, changed);
        Displays.manager(service).unregisterDisplayListener(this);
        clear();
    }

    /** Tells about Android's own slider, whoever moves it. */
    static ContentObserver watch(Context context, Runnable moved) {
        ContentObserver watcher = new ContentObserver(new Handler(Looper.getMainLooper())) {
            @Override public void onChange(boolean own) {
                moved.run();
            }
        };
        for (String name : new String[] {Settings.System.SCREEN_BRIGHTNESS, Settings.System.SCREEN_BRIGHTNESS_MODE}) {
            context.getContentResolver().registerContentObserver(Settings.System.getUriFor(name), false, watcher);
        }
        return watcher;
    }

    static void unwatch(Context context, ContentObserver watcher) {
        context.getContentResolver().unregisterContentObserver(watcher);
    }

    private static SharedPreferences keep(Context context) {
        return context.getSharedPreferences("light", Context.MODE_PRIVATE);
    }

    private static boolean same(Context context) {
        return keep(context).getBoolean("same", true);
    }

    private static int system(Context context, String name, int other) {
        return Settings.System.getInt(context.getContentResolver(), name, other);
    }

    /** What Android has now, automatic or not, in one number. */
    private static int android(Context context) {
        return system(context, Settings.System.SCREEN_BRIGHTNESS, 128) * 2 + (automatic(context) ? 1 : 0);
    }

    private static boolean automatic(Context context) {
        return system(context, Settings.System.SCREEN_BRIGHTNESS_MODE, 0) == Settings.System.SCREEN_BRIGHTNESS_MODE_AUTOMATIC;
    }

    /**
     * What the player chose where Cartigan can't change Android's own number, or -1. It needs the
     * service, and it ends as soon as Android's number moves, also while Cartigan wasn't running.
     */
    private static int chosen(Context context) {
        SharedPreferences keep = keep(context);
        boolean counts = running != null && same(context) && keep.getInt("android", -1) == android(context);
        return counts ? keep.getInt("level", -1) : -1;
    }

    /** From 0 to 255, as Android keeps it. */
    static int level(Context context) {
        int chosen = chosen(context);
        return Math.max(0, Math.min(255, chosen >= 0 ? chosen : system(context, Settings.System.SCREEN_BRIGHTNESS, 128)));
    }

    /** Returns false if nothing could change. */
    static boolean set(Context context, int level) {
        boolean kept = Device.light(context, level);
        if (!kept && (running == null || !same(context))) return false;
        if (kept) keep(context).edit().remove("level").apply();
        else keep(context).edit().putInt("level", level).putInt("android", android(context)).apply();
        if (running != null) running.follow();
        return true;
    }

    static void same(Context context, boolean on) {
        keep(context).edit().putBoolean("same", on).apply();
        if (running != null) running.place();
    }

    /** What a window asks for. */
    private static float wanted(Context context) {
        // Automatic brightness knows better, until the player moves a slider.
        if (!same(context) || chosen(context) < 0 && automatic(context)) return WindowManager.LayoutParams.BRIGHTNESS_OVERRIDE_NONE;
        // Android counts from 1 to 255, and a window from 0 to 1.
        return Math.max(0, level(context) - 1) / 254f;
    }

    /** One of Cartigan's own windows. */
    static void window(Window window) {
        WindowManager.LayoutParams own = window.getAttributes();
        float wanted = wanted(window.getContext());
        if (own.screenBrightness == wanted) return;
        own.screenBrightness = wanted;
        window.setAttributes(own);
    }

    private void clear() {
        for (View dot : dots) {
            try {
                dot.getContext().getSystemService(WindowManager.class).removeViewImmediate(dot);
            } catch (RuntimeException gone) {
                // It went with its screen.
            }
        }
        dots.clear();
    }

    private void place() {
        clear();
        if (!same(service)) return;
        for (Display display : Displays.own(service)) {
            Context on = service.createDisplayContext(display);
            View dot = new View(on);
            WindowManager.LayoutParams form = new WindowManager.LayoutParams(1, 1, WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,
                    WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE | WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE
                            | WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS, PixelFormat.TRANSLUCENT);
            form.gravity = android.view.Gravity.TOP | android.view.Gravity.LEFT;
            form.screenBrightness = wanted(service);
            form.setTitle("Cartigan brightness");
            try {
                on.getSystemService(WindowManager.class).addView(dot, form);
                dots.add(dot);
            } catch (RuntimeException refused) {
                // A screen that takes no windows keeps its own light.
            }
        }
    }

    private void follow() {
        float wanted = wanted(service);
        for (View dot : dots) {
            WindowManager.LayoutParams form = (WindowManager.LayoutParams) dot.getLayoutParams();
            if (form.screenBrightness == wanted) continue;
            form.screenBrightness = wanted;
            try {
                dot.getContext().getSystemService(WindowManager.class).updateViewLayout(dot, form);
            } catch (RuntimeException gone) {
                // It went with its screen.
            }
        }
    }

    @Override public void onDisplayAdded(int id) { place(); }
    @Override public void onDisplayRemoved(int id) { place(); }
    @Override public void onDisplayChanged(int id) {}
}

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
 * One brightness for both screens. The Thor's two screens have a light each, and Android's own
 * setting only reaches the upper one. A window on the lower one can ask for a brightness there, so
 * it always asks for the same. That window is one clear dot that nobody can touch. While the AYN
 * button's service runs it stays in every app, and otherwise the windows of Cartigan do it.
 * Everything here runs on the main thread.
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

    static boolean same(Context context) {
        return keep(context).getBoolean("same", true);
    }

    private static int system(Context context, String name, int other) {
        return Settings.System.getInt(context.getContentResolver(), name, other);
    }

    private static boolean automatic(Context context) {
        return system(context, Settings.System.SCREEN_BRIGHTNESS_MODE, 0) == Settings.System.SCREEN_BRIGHTNESS_MODE_AUTOMATIC;
    }

    /** From 0 to 255, as Android keeps it. */
    static int level(Context context) {
        return Math.max(0, Math.min(255, system(context, Settings.System.SCREEN_BRIGHTNESS, 128)));
    }

    /** Returns false if the player has to allow it first. */
    static boolean set(Context context, int level) {
        if (!Device.light(context, level)) return false;
        if (running != null) running.follow();
        return true;
    }

    static void same(Context context, boolean on) {
        keep(context).edit().putBoolean("same", on).apply();
        if (running != null) running.place();
        Below.follow(context);
    }

    /** What a window asks for. */
    private static float wanted(Context context) {
        // Automatic brightness knows better, until the player moves a slider.
        if (!same(context) || automatic(context)) return WindowManager.LayoutParams.BRIGHTNESS_OVERRIDE_NONE;
        // Android counts from 1 to 255, and a window from 0 to 1.
        return Math.max(0, level(context) - 1) / 254f;
    }

    /** One of Cartigan's own windows. */
    static void window(Window window) {
        WindowManager.LayoutParams own = window.getAttributes();
        boolean lower = Displays.isLower(window.getContext(), window.getWindowManager().getDefaultDisplay());
        float wanted = lower ? wanted(window.getContext()) : WindowManager.LayoutParams.BRIGHTNESS_OVERRIDE_NONE;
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
            if (!Displays.isLower(service, display)) continue;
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
    @Override public void onDisplayChanged(int id) {
        // The lower screen may have been off until now.
        if (dots.isEmpty()) place();
    }
}

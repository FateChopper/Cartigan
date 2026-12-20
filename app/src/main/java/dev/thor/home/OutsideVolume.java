package dev.thor.home;

import android.app.KeyguardManager;
import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.PixelFormat;
import android.media.AudioManager;
import android.os.Handler;
import android.os.Looper;
import android.os.PowerManager;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.WindowManager;
import android.widget.FrameLayout;

import static android.view.WindowManager.LayoutParams.*;

/** A short-lived media meter owned solely by the user's enabled accessibility service. */
final class OutsideVolume {
    private static SharedPreferences prefs(Context context) {
        return context.getSharedPreferences("cartigan_rocker", Context.MODE_PRIVATE);
    }
    // Foreground Home needs no accessibility service and never opts into it.
    static void restoreMeter(Context context, VolumeMeter meter) {
        SharedPreferences p=prefs(context);
        meter.style(p.getBoolean("themed",true),p.getString("accent","#007e71"),
            p.getBoolean("dark",false),p.getBoolean("motion",true),p.getBoolean("haptics",true));
    }

    static boolean ayn(Context context) { return prefs(context).getBoolean("ayn", false); }

    // Older builds had no separate AYN choice. Preserve an existing service on
    // upgrade, but never infer consent on a fresh install or overwrite a choice.
    static void migrateAynChoice(Context context, boolean bound) {
        SharedPreferences p = prefs(context);
        if (p.contains("ayn")) return;
        boolean legacy = false;
        try {
            android.content.pm.PackageInfo info = context.getPackageManager().getPackageInfo(context.getPackageName(), 0);
            legacy = info.firstInstallTime < info.lastUpdateTime;
        } catch (android.content.pm.PackageManager.NameNotFoundException | RuntimeException ignored) {}
        if (!legacy || bound) p.edit().putBoolean("ayn", legacy).apply();
    }
    static boolean optedIn(Context context) { return prefs(context).getBoolean("outside", false); }

    static void choose(Context context, boolean ayn, boolean outside) {
        prefs(context).edit().putBoolean("ayn", ayn).putBoolean("outside", outside).apply();
    }

    static void style(Context context, boolean themed, String accent, boolean dark) {
        SharedPreferences p = prefs(context);
        style(context, themed, accent, dark, p.getBoolean("motion", true), p.getBoolean("haptics", true));
    }

    static void style(Context context, boolean themed, String accent, boolean dark, boolean motion, boolean haptics) {
        SharedPreferences p = prefs(context);
        if (accent == null || !accent.matches("#[a-fA-F0-9]{6}")) accent = "#007e71";
        if (themed == p.getBoolean("themed", false) && dark == p.getBoolean("dark", false)
                && motion == p.getBoolean("motion", true) && haptics == p.getBoolean("haptics", true)
                && accent.equals(p.getString("accent", ""))) return;
        p.edit().putBoolean("themed", themed).putString("accent", accent).putBoolean("dark", dark)
            .putBoolean("motion", motion).putBoolean("haptics", haptics).apply();
    }

    private final Handler main = new Handler(Looper.getMainLooper());
    private final Runnable timeout = this::close;
    private final long[] owned = {-1, -1, -1};
    private final boolean[] active = new boolean[3];
    private FrameLayout panel;
    private WindowManager windows;
    private VolumeMeter meter;

    private void extend() {
        main.removeCallbacks(timeout);
        main.postDelayed(timeout, 1650);
    }

    static boolean unlocked(Context service) {
        try {
            return service.getSystemService(PowerManager.class).isInteractive() &&
                !service.getSystemService(KeyguardManager.class).isKeyguardLocked();
        } catch (RuntimeException unavailable) {
            return false;
        }
    }

    private void show(Context service, SharedPreferences p) {
        if (meter != null) return;
        windows = service.getSystemService(WindowManager.class);
        panel = new FrameLayout(service);
        meter = new VolumeMeter(panel, () -> {
            if (panel == null || panel.getParent() == null || AynKeyService.localVolume() ||
                    !unlocked(service) || !p.getBoolean("outside", false) || !p.getBoolean("themed", true))
                return false;
            extend();
            return true;
        });
        restoreMeter(service, meter);
        WindowManager.LayoutParams bounds = new WindowManager.LayoutParams(
            WRAP_CONTENT, WRAP_CONTENT, TYPE_ACCESSIBILITY_OVERLAY,
            FLAG_NOT_FOCUSABLE | FLAG_NOT_TOUCHABLE | FLAG_SECURE, PixelFormat.TRANSLUCENT);
        bounds.gravity = Gravity.TOP | Gravity.CENTER_HORIZONTAL;
        windows.addView(panel, bounds);
    }

    void close() {
        main.removeCallbacks(timeout);
        // Still consume the matching UP, but never replay a retired hold
        // into the next overlay, even if it belongs to the other direction.
        java.util.Arrays.fill(active, false);
        if (meter != null) meter.pause();
        try {
            if (panel != null && panel.getParent() != null) windows.removeViewImmediate(panel);
        } catch (RuntimeException detached) { /* Window manager already revoked the token. */ }
        panel = null;
        meter = null;
        windows = null;
    }

    // Never inspect text or the foreground application. Check only volume key codes.
    boolean key(Context service, KeyEvent event, boolean home) {
        int code = event.getKeyCode();
        int slot = code == KeyEvent.KEYCODE_VOLUME_UP ? 0 : code == KeyEvent.KEYCODE_VOLUME_DOWN ? 1 :
                   code == KeyEvent.KEYCODE_VOLUME_MUTE ? 2 : -1;
        if (slot < 0) return false;
        // A focus transfer need not trigger onResume. Retire the old overlay,
        // but keep the original down/up pair together across the handoff.
        if (home && panel != null) close();
        boolean ours = owned[slot] == event.getDownTime();
        if (event.getAction() == KeyEvent.ACTION_UP || event.isCanceled()) {
            if (ours) {
                owned[slot] = -1;
                if (active[slot] && meter != null) meter.key(event);
                active[slot] = false;
            }
            return ours;
        }
        if (event.getAction() != KeyEvent.ACTION_DOWN) return false;
        // A delayed DOWN must not take ownership away from a newer hold.
        if (event.getDownTime() < owned[slot] || (ours && !active[slot])) return true;
        if (!ours) {
            if (event.getRepeatCount() != 0) return false;
            owned[slot] = -1;
            active[slot] = false;
        }
        if (home) return ours; // The foreground activity owns its existing local indicator.
        try {
            SharedPreferences p = prefs(service);
            if (!p.getBoolean("outside", false) || !p.getBoolean("themed", true)) {
                close();
                return ours;
            }
            AudioManager audio = service.getSystemService(AudioManager.class);
            if (!unlocked(service) ||
                    audio.getMode() != AudioManager.MODE_NORMAL || audio.isVolumeFixed()) {
                close();
                return ours;
            }
            // Obtain the limited, touch-through window before changing the stream.
            show(service, p);
            if (panel.getParent() == null || !meter.key(event)) {
                close();
                return ours;
            }
            owned[slot] = event.getDownTime();
            active[slot] = true;
            extend();
            return true;
        } catch (RuntimeException unavailable) {
            close();
            return ours;
        }
    }
}

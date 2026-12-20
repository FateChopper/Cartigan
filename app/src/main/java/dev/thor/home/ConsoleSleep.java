package dev.thor.home;

import android.accessibilityservice.AccessibilityService;
import android.app.KeyguardManager;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.SharedPreferences;
import android.media.AudioManager;
import android.os.BatteryManager;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.os.PowerManager;
import android.os.SystemClock;
import android.view.KeyEvent;

/** Device-local consent only. No timers or measurements survive a service disconnect. */
final class ConsoleSleep {
    private final AccessibilityService service;
    private final Runnable changed, screenOff;
    private final Handler main = new Handler(Looper.getMainLooper());
    private Runnable timer;
    private long deadline, offAt = -1;
    private int offLevel;
    private Long standbySeconds;
    private Integer batteryDrop;
    private boolean listening;
    private String result = "idle";
    private boolean reporting;
    private long offUptime = -1;
    private final java.util.ArrayDeque<String> cycles = new java.util.ArrayDeque<>(6);

    // Android elapsed time includes suspend. Uptime omits it. Sample at the
    // existing event boundaries only, without timers, wake locks or polling.
    private void finishCycle(long elapsed, long uptime, int level) {
        if (!reporting || offUptime < 0 || elapsed < 0) return;
        long awake = uptime - offUptime;
        // Consecutive clock reads may straddle a millisecond boundary.
        Long suspended = awake < 0 || awake > elapsed + 2 ? null : Math.max(0, elapsed - awake);
        if (cycles.size() == 6) cycles.removeLast();
        cycles.addFirst("{\"ms\":" + elapsed + ",\"suspended\":" + suspended
            + ",\"before\":" + (offLevel < 0 ? null : offLevel)
            + ",\"after\":" + (level < 0 ? null : level) + "}");
    }

    private void stopReport() {
        reporting = false;
        offUptime = -1;
        cycles.clear();
        standbySeconds = null;
        batteryDrop = null;
    }


    ConsoleSleep(AccessibilityService service, Runnable changed, Runnable screenOff) {
        this.service = service;
        this.changed = changed;
        this.screenOff = screenOff;
    }

    private static SharedPreferences prefs(Context context) {
        return context.getSharedPreferences("cartigan_sleep", Context.MODE_PRIVATE);
    }

    static boolean enabled(Context context) { return prefs(context).getBoolean("enabled", false); }

    static void enable(Context context, boolean on) {
        SharedPreferences.Editor edit = prefs(context).edit().putBoolean("enabled", on);
        if (!on) edit.putBoolean("pauseMedia", false);
        edit.apply();
    }

    // All fields are numbers, booleans, nulls or fixed internal result codes.
    static String status(Context context, ConsoleSleep live) {
        boolean on = enabled(context);
        boolean reporting = on && live != null && live.reporting;
        long left = on && live != null ? live.deadline - SystemClock.elapsedRealtime() : 0;
        return "{\"enabled\":" + on + ",\"connected\":" + (live != null)
            + ",\"pauseMedia\":" + (on && prefs(context).getBoolean("pauseMedia", false))
            + ",\"seconds\":" + Math.max(0, (left + 999) / 1000)
            + ",\"reporting\":" + reporting
            + ",\"cycles\":[" + (reporting ? String.join(",", live.cycles) : "") + "]"
            + ",\"standbySeconds\":" + (live == null ? null : live.standbySeconds)
            + ",\"batteryDrop\":" + (live == null ? null : live.batteryDrop)
            + ",\"result\":\"" + (live == null ? "idle" : live.result) + "\"}";
    }

    void connect() {
        if (listening || !enabled(service)) return;
        IntentFilter filter = new IntentFilter(Intent.ACTION_SCREEN_OFF);
        filter.addAction(Intent.ACTION_SCREEN_ON);
        try {
            if (Build.VERSION.SDK_INT >= 33)
                service.registerReceiver(screen, filter, Context.RECEIVER_NOT_EXPORTED);
            else service.registerReceiver(screen, filter);
            listening = true;
            result = "idle";
        } catch (RuntimeException blocked) {
            result = "failed";
        }
    }

    private int battery() {
        try {
            int n = service.getSystemService(BatteryManager.class)
                .getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY);
            return n >= 0 && n <= 100 ? n : -1;
        } catch (RuntimeException unavailable) { return -1; }
    }

    private void pauseMusic() {
        if (!prefs(service).getBoolean("pauseMedia", false)) return;
        try {
            AudioManager audio = service.getSystemService(AudioManager.class);
            if (audio.getMode() != AudioManager.MODE_NORMAL || !audio.isMusicActive() ||
                    service.getSystemService(PowerManager.class).isInteractive()) return;
            audio.dispatchMediaKeyEvent(new KeyEvent(KeyEvent.ACTION_DOWN, KeyEvent.KEYCODE_MEDIA_PAUSE));
            audio.dispatchMediaKeyEvent(new KeyEvent(KeyEvent.ACTION_UP, KeyEvent.KEYCODE_MEDIA_PAUSE));
        } catch (RuntimeException ignored) { /* A media session need not accept remote controls. */ }
    }

    private final BroadcastReceiver screen = new BroadcastReceiver() {
        @Override public void onReceive(Context context, Intent intent) {
            if (!listening || !enabled(service)) return;
            long now = SystemClock.elapsedRealtime();
            if (Intent.ACTION_SCREEN_OFF.equals(intent.getAction())) {
                if (offAt >= 0) return;
                offUptime = reporting ? SystemClock.uptimeMillis() : -1;
                screenOff.run();
                if (timer != null) cancel("cancelled");
                offAt = now;
                offLevel = battery();
                pauseMusic();
            } else if (Intent.ACTION_SCREEN_ON.equals(intent.getAction()) && offAt >= 0) {
                long elapsed = now - offAt;
                long uptime = reporting ? SystemClock.uptimeMillis() : -1;
                int level = battery();
                finishCycle(elapsed, uptime, level);
                standbySeconds = Math.max(0, elapsed) / 1000;
                batteryDrop = offLevel < 0 || level < 0 ? null : offLevel - level;
                offAt = -1;
                changed.run();
            }
        }
    };

    private void cancel(String outcome) {
        if (timer != null) main.removeCallbacks(timer);
        timer = null;
        deadline = 0;
        result = outcome;
    }

    private boolean available() {
        try {
            if (!service.getSystemService(PowerManager.class).isInteractive() ||
                    service.getSystemService(KeyguardManager.class).isKeyguardLocked()) {
                result = "asleep";
                return false;
            }
            if (service.getSystemService(AudioManager.class).getMode() != AudioManager.MODE_NORMAL) {
                result = "call";
                return false;
            }
            return true;
        } catch (RuntimeException blocked) {
            result = "failed";
            return false;
        }
    }

    private void lock() {
        if (!available()) return;
        try {
            result = service.performGlobalAction(AccessibilityService.GLOBAL_ACTION_LOCK_SCREEN)
                ? "locked" : "failed";
        } catch (RuntimeException rejected) { result = "failed"; }
    }

    void action(String command) {
        if (!enabled(service)) return;
        switch (command) {
            case "pauseOn": case "pauseOff":
                prefs(service).edit().putBoolean("pauseMedia", "pauseOn".equals(command)).apply();
                return;
            case "startReport":
                if (listening && offAt < 0) {
                    reporting = true;
                    if ("reportUnavailable".equals(result)) result = "idle";
                } else result = "reportUnavailable";
                return;
            case "stopReport": stopReport(); return;
            case "cancel": cancel("cancelled"); return;
            case "now": cancel("idle"); lock(); return;
            case "5": case "15": case "30": case "60": case "90": case "120": break;
            default: return;
        }
        cancel("idle");
        if (!listening) { result = "failed"; return; }
        if (!available()) return;
        long delay = Long.parseLong(command) * 60000L;
        deadline = SystemClock.elapsedRealtime() + delay;
        result = "scheduled";
        // Handler never wakes a sleeping device. Reject late deliveries as well
        // as old callbacks queued before a replacement, disconnect or cancel.
        timer = new Runnable() {
            @Override public void run() {
                if (timer != this || !listening || !enabled(service)) return;
                long late = SystemClock.elapsedRealtime() - deadline;
                cancel("expired");
                if (late >= 0 && late <= 15000) lock();
                changed.run();
            }
        };
        if (!main.postDelayed(timer, delay)) cancel("failed");
    }

    void interrupt() {
        if (timer == null) return;
        cancel("interrupted");
        changed.run();
    }

    void close() {
        cancel("idle");
        offAt = -1;
        stopReport();
        if (!listening) return;
        listening = false;
        try { service.unregisterReceiver(screen); }
        catch (IllegalArgumentException ignored) { /* Already removed by Android. */ }
    }
}

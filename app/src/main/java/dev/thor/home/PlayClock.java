package dev.thor.home;

import android.app.Activity;
import android.app.KeyguardManager;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.os.Build;
import android.os.PowerManager;
import android.os.SystemClock;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * Main-thread, in-memory session estimate. Only a recent successful launch can
 * arm the next pause. We cannot distinguish gameplay from subsequent apps
 * before the launcher returns. No app inventory, usage logs or polling.
 */
final class PlayClock implements AutoCloseable {
    private static final long HANDOFF_MS = 10_000L;
    private static final long STALE_MS = 24L * 60 * 60 * 1000;
    private final Activity host;
    private String titleId;
    private long launchedAt, intervalStart, awakeStart, total;
    private BroadcastReceiver screen;

    PlayClock(Activity host) { this.host = host; }

    void launch(String id) {
        close();
        if (id == null || id.isEmpty()) return;
        titleId = id;
        launchedAt = SystemClock.elapsedRealtime();
    }

    void pause() {
        if (titleId == null || screen != null) return;
        if (SystemClock.elapsedRealtime() - launchedAt > HANDOFF_MS) {
            close();
            return;
        }
        IntentFilter filter = new IntentFilter(Intent.ACTION_SCREEN_OFF);
        filter.addAction(Intent.ACTION_SCREEN_ON);
        filter.addAction(Intent.ACTION_USER_PRESENT);
        BroadcastReceiver receiver = new ScreenReceiver();
        try {
            if (Build.VERSION.SDK_INT >= 33) {
                host.registerReceiver(receiver, filter, Context.RECEIVER_NOT_EXPORTED);
            } else {
                host.registerReceiver(receiver, filter);
            }
            screen = receiver;
            startIfUnlocked();
        } catch (RuntimeException unavailable) {
            // Skip this session if the system cannot deliver display changes.
            close();
        }
    }

    private boolean expired() {
        return SystemClock.elapsedRealtime() - launchedAt > STALE_MS;
    }

    private final class ScreenReceiver extends BroadcastReceiver {
        @Override public void onReceive(Context context, Intent intent) {
            // A queued event from another title must not change this session.
            if (this != screen) return;
            if (expired()) {
                close();
            } else if (Intent.ACTION_SCREEN_OFF.equals(intent.getAction())) {
                finishInterval();
            } else {
                try {
                    startIfUnlocked();
                } catch (RuntimeException unavailable) {
                    // A failed power or lock-state query cannot verify awake time.
                    close();
                }
            }
        }
    }

    private void startIfUnlocked() {
        PowerManager power = host.getSystemService(PowerManager.class);
        KeyguardManager guard = host.getSystemService(KeyguardManager.class);
        if (intervalStart < 0 && power != null && power.isInteractive()
                && guard != null && !guard.isKeyguardLocked() && !guard.isDeviceLocked()) {
            intervalStart = SystemClock.elapsedRealtime();
            awakeStart = SystemClock.uptimeMillis();
        }
    }

    private void finishInterval() {
        if (intervalStart < 0) return;
        // A cached process may receive a delayed display broadcast. Bound the
        // elapsed interval by CPU uptime so deep sleep cannot inflate it.
        long elapsed = SystemClock.elapsedRealtime() - intervalStart;
        long awake = SystemClock.uptimeMillis() - awakeStart;
        total += Math.max(0, Math.min(elapsed, awake));
        intervalStart = -1;
    }

    JSONObject resume() {
        try {
            if (screen == null || expired()) return null;
            finishInterval();
            if (total < 1000) return null;
            return new JSONObject().put("id", titleId).put("seconds", total / 1000);
        } catch (JSONException invalid) {
            return null;
        } finally {
            close();
        }
    }

    @Override public void close() {
        BroadcastReceiver receiver = screen;
        screen = null;
        if (receiver != null) {
            try { host.unregisterReceiver(receiver); }
            catch (RuntimeException unavailable) { /* Detached receiver is already inert. */ }
        }
        titleId = null;
        total = 0;
        intervalStart = -1;
    }
}

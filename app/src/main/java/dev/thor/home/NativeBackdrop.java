package dev.thor.home;

import android.animation.ValueAnimator;
import android.content.Context;
import android.content.SharedPreferences;
import android.os.PowerManager;
import android.os.SystemClock;
import android.view.View;

/** Native Home has no web renderer. Only the foreground Home panel owns this clock. */
final class NativeBackdrop implements Runnable {
    private static final String FILE = "cartigan.startup";
    private final PocketStyle.Pearl art;
    private final View panel;
    private final PowerManager power;
    private long last, checkPower, elapsed;
    private int speed;
    private boolean saving;

    NativeBackdrop(View panel, PocketStyle.Pearl art) {
        this.panel = panel;
        this.art = art;
        power = panel.getContext().getSystemService(PowerManager.class);
    }

    static void remember(Context context, boolean motion, String pace, String icons) {
        int rate = !motion ? 0 : "Slow".equals(pace) ? 1 : "Lively".equals(pace) ? 3 : 2;
        int count = "None".equals(icons) ? 0 : "Half".equals(icons) ? 1 : 2;
        SharedPreferences prefs = context.getSharedPreferences(FILE, Context.MODE_PRIVATE);
        if (prefs.getInt("waveRate", 2) != rate || prefs.getInt("waveIcons", 2) != count)
            prefs.edit().putInt("waveRate", rate).putInt("waveIcons", count).apply();
    }

    void enable() {
        SharedPreferences prefs = panel.getContext().getSharedPreferences(FILE, Context.MODE_PRIVATE);
        speed = Math.max(0, Math.min(3, prefs.getInt("waveRate", 2)));
        art.density(prefs.getInt("waveIcons", 2));
        focus(panel.hasWindowFocus());
    }

    void focus(boolean active) {
        panel.removeCallbacks(this);
        last = checkPower = 0;
        if (active && speed > 0 && panel.isAttachedToWindow()) panel.post(this);
    }

    @Override public void run() {
        if (speed == 0 || !panel.isAttachedToWindow() || !panel.isShown() ||
                !panel.hasWindowFocus()) return;
        long now = SystemClock.uptimeMillis();
        if (now >= checkPower) {
            saving = power != null && power.isPowerSaveMode();
            checkPower = now + 1500;
        }
        if (saving || !ValueAnimator.areAnimatorsEnabled()) {
            last = 0;
            panel.postDelayed(this, 1500);
            return;
        }
        if (last > 0) elapsed += Math.min(150, now - last) * speed;
        last = now;
        art.phase((elapsed % 24000) * Math.PI / 12000);
        panel.postOnAnimation(this);
    }
}

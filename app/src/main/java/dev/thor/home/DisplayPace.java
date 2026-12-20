package dev.thor.home;

import android.os.PowerManager;
import android.view.Display;
import android.view.Window;
import android.view.WindowManager;
import java.util.Locale;

/** Prefer a smooth rate on this window only. Never switch resolution or change OS settings. */
final class DisplayPace {
    private DisplayPace() {}

    static float target(Display display) {
        if (display == null || !display.isValid()) return 0;
        Display.Mode active = display.getMode();
        float best = 0;
        for (Display.Mode mode : display.getSupportedModes()) {
            if (mode.getPhysicalWidth() != active.getPhysicalWidth()
                    || mode.getPhysicalHeight() != active.getPhysicalHeight()) continue;
            float rate = mode.getRefreshRate();
            if (rate > best && rate <= 120.5f) best = rate;
        }
        return best;
    }

    static void prefer(Window window) {
        if (window == null) return;
        try {
            PowerManager power = window.getContext().getSystemService(PowerManager.class);
            float rate = power != null && power.isPowerSaveMode() ? 0 :
                    target(window.getWindowManager().getDefaultDisplay());
            WindowManager.LayoutParams attrs = window.getAttributes();
            if (attrs.preferredRefreshRate == rate) return;
            attrs.preferredRefreshRate = rate;
            window.setAttributes(attrs);
        } catch (RuntimeException detached) {
            // A hinge or external display can disconnect during window creation.
        }
    }

    static String describe(String label, Display d) {
        if (d == null || !d.isValid()) return "";
        return String.format(Locale.US, "\n%s  %.1f Hz  ·  supported target %.1f Hz",
                label, d.getRefreshRate(), target(d));
    }
}

package dev.thor.cartigan;

import android.app.Activity;
import android.content.Context;
import android.hardware.display.DisplayManager;
import android.os.PowerManager;
import android.view.Display;
import android.view.Window;
import android.view.WindowManager;

/** Tells the Thor's two screens apart by their size, never by which one Android calls the main one. */
final class Displays {
    private Displays() {}

    static boolean isLower(Display display) {
        Display.Mode mode = display.getMode();
        int width = mode.getPhysicalWidth(), height = mode.getPhysicalHeight();
        return Math.max(width, height) == 1240 && Math.min(width, height) == 1080;
    }

    static boolean attached(Context context, Display display) {
        return display.isValid() && manager(context).getDisplay(display.getDisplayId()) != null;
    }

    /** The other built-in screen, or null. A TV or a cast never counts. */
    static Display other(Activity activity) {
        Display own = activity.getWindowManager().getDefaultDisplay();
        for (Display display : activity.getSystemService(DisplayManager.class).getDisplays()) {
            if (!display.isValid() || display.getDisplayId() == own.getDisplayId()
                    || (display.getFlags() & Display.FLAG_PRIVATE) != 0 || display.getState() == Display.STATE_OFF) continue;
            if (isLower(display) != isLower(own)) {
                boolean paired = isLower(own) ? display.getDisplayId() == Display.DEFAULT_DISPLAY : true;
                if (paired) return display;
            }
        }
        return null;
    }

    /** Asks for the panel's best rate up to 120 Hz at its current resolution. */
    static void pace(Window window, Display display) {
        float best = 0;
        PowerManager power = window.getContext().getSystemService(PowerManager.class);
        if (power == null || !power.isPowerSaveMode()) {
            Display.Mode active = display.getMode();
            for (Display.Mode mode : display.getSupportedModes()) {
                boolean same = mode.getPhysicalWidth() == active.getPhysicalWidth()
                        && mode.getPhysicalHeight() == active.getPhysicalHeight();
                if (same && mode.getRefreshRate() <= 120.5f) best = Math.max(best, mode.getRefreshRate());
            }
        }
        WindowManager.LayoutParams wanted = window.getAttributes();
        if (wanted.preferredRefreshRate == best) return;
        wanted.preferredRefreshRate = best;
        window.setAttributes(wanted);
    }

    static DisplayManager manager(Context context) { return context.getSystemService(DisplayManager.class); }
}

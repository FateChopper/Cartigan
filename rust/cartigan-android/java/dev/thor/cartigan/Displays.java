package dev.thor.cartigan;

import android.app.Activity;
import android.content.Context;
import android.hardware.display.DisplayManager;
import android.os.Build;
import android.os.PowerManager;
import android.view.Display;
import android.view.Surface;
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

    /** The Thor's own screens that are on, the upper one first. A window on a TV would end its mirror. */
    static java.util.List<Display> own(Context context) {
        java.util.List<Display> own = new java.util.ArrayList<>();
        for (Display display : manager(context).getDisplays()) {
            if (!display.isValid() || (display.getFlags() & Display.FLAG_PRIVATE) != 0 || display.getState() == Display.STATE_OFF
                    || display.getDisplayId() != Display.DEFAULT_DISPLAY && !isLower(display)) continue;
            own.add(isLower(display) ? own.size() : 0, display);
        }
        return own;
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

    /** The fastest rate a screen reports at its current resolution, or null while saving power. */
    private static Display.Mode fastest(Context context, Display display) {
        PowerManager power = context.getSystemService(PowerManager.class);
        if (power != null && power.isPowerSaveMode()) return null;
        Display.Mode active = display.getMode(), best = active;
        for (Display.Mode mode : display.getSupportedModes()) {
            if (mode.getPhysicalWidth() == active.getPhysicalWidth()
                    && mode.getPhysicalHeight() == active.getPhysicalHeight()
                    && mode.getRefreshRate() > best.getRefreshRate()) best = mode;
        }
        return best;
    }

    /**
     * Asks for a screen's fastest mode. An overclocked screen can run faster than anything it reports,
     * so a slow mode is never asked for: that would hold the screen back.
     */
    static void pace(Window window, Display display) {
        Display.Mode best = fastest(window.getContext(), display);
        boolean quick = best != null && best.getRefreshRate() >= 90;
        int mode = quick ? best.getModeId() : 0;
        WindowManager.LayoutParams wanted = window.getAttributes();
        if (wanted.preferredDisplayModeId == mode) return;
        wanted.preferredDisplayModeId = mode;
        window.setAttributes(wanted);
    }

    /** Tells Android how fast this surface changes, and returns the rate that the screen reports. */
    static float pace(Surface surface, Display display) {
        float reported = display == null ? 60 : display.getRefreshRate();
        if (Build.VERSION.SDK_INT >= 30 && surface.isValid()) {
            try {
                surface.setFrameRate(Math.max(120, reported), Surface.FRAME_RATE_COMPATIBILITY_DEFAULT);
            } catch (RuntimeException gone) {
                // The surface went away meanwhile.
            }
        }
        return reported;
    }

    static DisplayManager manager(Context context) { return context.getSystemService(DisplayManager.class); }
}

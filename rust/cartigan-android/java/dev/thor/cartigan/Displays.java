package dev.thor.cartigan;

import android.app.Activity;
import android.content.Context;
import android.hardware.display.DisplayManager;
import android.os.Build;
import android.os.PowerManager;
import android.view.Display;
import android.view.InputDevice;
import android.view.KeyEvent;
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

    /** On, and not a private one that some app made. */
    private static boolean usable(Display display) {
        return display.isValid() && (display.getFlags() & Display.FLAG_PRIVATE) == 0 && display.getState() != Display.STATE_OFF;
    }

    /** The Thor's own screens that are on, the upper one first. A window on a TV would end its mirror. */
    static java.util.List<Display> own(Context context) {
        java.util.List<Display> own = new java.util.ArrayList<>();
        for (Display display : manager(context).getDisplays()) {
            if (!usable(display) || display.getDisplayId() != Display.DEFAULT_DISPLAY && !isLower(display)) continue;
            own.add(isLower(display) ? own.size() : 0, display);
        }
        return own;
    }

    /** The other built-in screen, or null. A TV or a cast never counts. */
    static Display other(Activity activity) {
        Display own = activity.getWindowManager().getDefaultDisplay();
        boolean lower = isLower(own);
        for (Display display : manager(activity).getDisplays()) {
            if (!usable(display) || isLower(display) == lower) continue;
            if (!lower || display.getDisplayId() == Display.DEFAULT_DISPLAY) return display;
        }
        return null;
    }

    /** Whether Android shows the upper screen on a TV, a monitor or a cast too. */
    static boolean onTv(Context context) {
        for (Display display : manager(context).getDisplays(DisplayManager.DISPLAY_CATEGORY_PRESENTATION)) {
            if (usable(display) && display.getDisplayId() != Display.DEFAULT_DISPLAY && !isLower(display)) return true;
        }
        return false;
    }

    /** Whether a controller is connected that isn't built in. */
    static boolean hasController() {
        for (int id : InputDevice.getDeviceIds()) {
            InputDevice device = InputDevice.getDevice(id);
            if (device != null && !device.isVirtual() && device.isExternal() && device.supportsSource(InputDevice.SOURCE_GAMEPAD)) return true;
        }
        return false;
    }

    /** The edge where the charger goes in. Phones have it below the screen, and turn. The Thor and other handhelds don't. */
    static int port(Activity activity) {
        if (hasButtons() || other(activity) != null) return Native.PORT_BOTTOM;
        return switch (activity.getWindowManager().getDefaultDisplay().getRotation()) {
            case Surface.ROTATION_90 -> Native.PORT_RIGHT;
            case Surface.ROTATION_180 -> Native.PORT_TOP;
            case Surface.ROTATION_270 -> Native.PORT_LEFT;
            default -> Native.PORT_BOTTOM;
        };
    }

    /** Whether the device has its own buttons, like a handheld. Those are made to be held one way. */
    static boolean hasButtons() {
        for (int id : InputDevice.getDeviceIds()) {
            InputDevice device = InputDevice.getDevice(id);
            if (device != null && !device.isVirtual() && !device.isExternal() && device.supportsSource(InputDevice.SOURCE_GAMEPAD)
                    && device.hasKeys(KeyEvent.KEYCODE_BUTTON_A)[0]) return true;
        }
        return false;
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

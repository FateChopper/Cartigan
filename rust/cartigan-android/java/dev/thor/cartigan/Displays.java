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

/** The device's own screens, and which of them is the lower one. See {@link Panels} for how it tells. */
final class Displays {
    private Displays() {}

    /** Whether it is the lower one of two screens, also while the other one sleeps. */
    static boolean isLower(Context context, Display display) {
        Panels.Panel panel = panel(display);
        Display main = main(context), second = second(context);
        if (main == null || second == null) return panel.isThor();
        return Panels.lower(panel(main), panel(second)).id() == panel.id();
    }

    private static Display main(Context context) { return manager(context).getDisplay(Display.DEFAULT_DISPLAY); }

    /** The other built-in screen besides Android's main one, on or not, or null. A TV or a cast never counts. */
    private static Display second(Context context) {
        Display main = main(context);
        if (main == null) return null;
        java.util.List<Panels.Panel> others = new java.util.ArrayList<>();
        for (Display display : manager(context).getDisplays()) {
            boolean open = display.isValid() && (display.getFlags() & Display.FLAG_PRIVATE) == 0;
            if (open && display.getDisplayId() != Display.DEFAULT_DISPLAY) others.add(panel(display));
        }
        if (others.isEmpty()) return null;
        Panels.Panel second = Panels.second(panel(main), others, () -> hasButtons() || named());
        return second == null ? null : manager(context).getDisplay(second.id());
    }

    /** Handhelds with two screens, in case their buttons say that they are a controller of their own. */
    private static boolean named() {
        String name = (Build.MODEL + ' ' + Build.PRODUCT).toLowerCase(java.util.Locale.ROOT).replaceAll("[^a-z0-9]", "");
        for (String known : new String[] {"thor", "pocketduo", "pocketds", "rgds", "rgdds", "sugar1"}) if (name.contains(known)) return true;
        return false;
    }

    private static Panels.Panel panel(Display display) {
        Display.Mode mode = display.getMode();
        int width = mode.getPhysicalWidth(), height = mode.getPhysicalHeight();
        boolean fixed = true;
        for (Display.Mode other : display.getSupportedModes()) {
            fixed &= other.getPhysicalWidth() == width && other.getPhysicalHeight() == height;
        }
        return new Panels.Panel(display.getDisplayId(), width, height, type(display),
                (display.getFlags() & Display.FLAG_PRESENTATION) != 0, fixed);
    }

    /** Built in, external and so on. Android has it for its own tests only, so it may be out of reach. */
    static int type(Display display) {
        try {
            return (int) Display.class.getMethod("getType").invoke(display);
        } catch (ReflectiveOperationException | RuntimeException hidden) {
            return Panels.UNKNOWN;
        }
    }

    static boolean attached(Context context, Display display) {
        return display.isValid() && manager(context).getDisplay(display.getDisplayId()) != null;
    }

    /** On, and not a private one that some app made. */
    private static boolean usable(Display display) {
        return display.isValid() && (display.getFlags() & Display.FLAG_PRIVATE) == 0 && display.getState() != Display.STATE_OFF;
    }

    /** The device's own screens that are on, the upper one first. A window on a TV would end its mirror. */
    static java.util.List<Display> own(Context context) {
        java.util.List<Display> own = new java.util.ArrayList<>();
        for (Display display : new Display[] {main(context), second(context)}) {
            if (display != null && usable(display)) own.add(isLower(context, display) ? own.size() : 0, display);
        }
        return own;
    }

    /** The other built-in screen, if it is on, or null. */
    static Display other(Activity activity) {
        Display second = second(activity);
        if (second == null) return null;
        int own = activity.getWindowManager().getDefaultDisplay().getDisplayId();
        Display other = own == second.getDisplayId() ? main(activity) : second;
        return other != null && usable(other) ? other : null;
    }

    /** Whether Android shows its main screen on a TV, a monitor or a cast too. */
    static boolean onTv(Context context) {
        Display second = second(context);
        for (Display display : manager(context).getDisplays(DisplayManager.DISPLAY_CATEGORY_PRESENTATION)) {
            boolean own = display.getDisplayId() == Display.DEFAULT_DISPLAY || second != null && display.getDisplayId() == second.getDisplayId();
            if (usable(display) && !own) return true;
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

    /** The edge where the charger goes in. Phones have it below the screen, and turn. Handhelds don't. */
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

    /**
     * The buttons stay with Cartigan's main window. A window that only gives up the buttons stands over
     * every keyboard that Android shows on its screen, so this one also says that it belongs under them.
     */
    static void underKeyboards(Window window) {
        window.addFlags(WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE | WindowManager.LayoutParams.FLAG_ALT_FOCUSABLE_IM);
        window.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_NOTHING);
    }

    static DisplayManager manager(Context context) { return context.getSystemService(DisplayManager.class); }
}

package dev.thor.cartigan;

import android.accessibilityservice.AccessibilityService;
import android.accessibilityservice.AccessibilityServiceInfo;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.provider.Settings;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.accessibility.AccessibilityEvent;

/**
 * The Thor's AYN button. Android reports it as another Home button, and only a service like this one
 * can tell the two apart. The player turns it on. It sees no windows and no text, and keeps no keys.
 * Of the other buttons it only takes the volume ones, for Cartigan's own slider, see Rocker.java. In
 * any other app or game the button opens QuickMenu on top, even when Android closed the rest of
 * Cartigan. Everything here runs on the main thread.
 */
public final class AynKeys extends AccessibilityService {
    /** The number of the switch inside the Thor. Home has another one. */
    private static final int SWITCH = 194;
    private static AynKeys running;
    private static HomeActivity home;
    private long pressed = -1;
    /** Nothing of Cartigan could show, so the button did what Android does. */
    private boolean passing;
    /** This press of Home leads back from a game on the lower screen, where Android ignores it. */
    private boolean back;
    private Light light;
    private android.content.BroadcastReceiver volume;
    /** Nothing stays open while the device sleeps. */
    private final android.content.BroadcastReceiver asleep = new android.content.BroadcastReceiver() {
        @Override public void onReceive(Context context, Intent intent) {
            QuickMenu.drop();
            Rocker.asleep();
        }
    };

    static void watch(HomeActivity activity) {
        home = activity;
        activity.aynAllowed(running != null);
    }

    static void unwatch(HomeActivity activity) {
        if (home == activity) home = null;
        Rocker.unwatch(activity);
    }

    /** The list where the player turns it on, with Cartigan marked where Android can do that. */
    static Intent settings(Context context) {
        String name = new ComponentName(context, AynKeys.class).flattenToString();
        Bundle mark = new Bundle();
        mark.putString(":settings:fragment_args_key", name);
        return new Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS)
                .putExtra(":settings:fragment_args_key", name).putExtra(":settings:show_fragment_args", mark);
    }

    /** For what stands on top of other apps, or null while the player has it off. */
    static AccessibilityService service() {
        return running;
    }

    static void perform(String what) {
        AynKeys service = running;
        if (service == null) return;
        int action = switch (what) {
            case "screenshot" -> GLOBAL_ACTION_TAKE_SCREENSHOT;
            case "sleep" -> GLOBAL_ACTION_LOCK_SCREEN;
            default -> GLOBAL_ACTION_RECENTS;
        };
        // The strip is not part of the picture.
        long wait = action == GLOBAL_ACTION_TAKE_SCREENSHOT ? 450 : 0;
        new Handler(Looper.getMainLooper()).postDelayed(() -> {
            if (running == service) service.performGlobalAction(action);
        }, wait);
    }

    @Override protected void onServiceConnected() {
        AccessibilityServiceInfo info = getServiceInfo();
        // Not one event of other apps. The buttons come without them.
        info.eventTypes = 0;
        setServiceInfo(info);
        running = this;
        light = new Light(this);
        volume = Below.watch(this);
        Rocker.start(this);
        registerReceiver(asleep, new android.content.IntentFilter(Intent.ACTION_SCREEN_OFF));
        Rest.start(this);
        if (home != null) home.aynAllowed(true);
    }

    @Override public boolean onUnbind(Intent intent) {
        stop();
        return super.onUnbind(intent);
    }

    @Override public void onDestroy() {
        stop();
        super.onDestroy();
    }

    private void stop() {
        if (running != this) return;
        running = null;
        QuickMenu.drop();
        Rocker.stop();
        Keyboard.replace();
        light.close();
        unregisterReceiver(volume);
        unregisterReceiver(asleep);
        if (home != null) home.aynAllowed(false);
    }

    @Override protected boolean onKeyEvent(KeyEvent event) {
        if (Rocker.press(home, event)) return true;
        if (event.getKeyCode() == KeyEvent.KEYCODE_HOME && event.getScanCode() != SWITCH) {
            boolean down = event.getAction() == KeyEvent.ACTION_DOWN;
            if (down && event.getRepeatCount() == 0) back = home != null && home.playsBelow();
            if (back && !down && !event.isCanceled() && home != null) home.backFromBelow();
            if (back) return true;
        }
        // Android sends the buttons to whichever screen was touched last, and the menu needs them.
        InputDevice device = event.getDevice();
        if (event.getScanCode() != SWITCH || device == null || device.isExternal()
                || !"gpio-keys".equals(device.getName())) return QuickMenu.press(event);
        // One press counts once, however long it is held, and a lost release does no harm.
        if (event.getAction() == KeyEvent.ACTION_DOWN && event.getRepeatCount() == 0
                && !event.isCanceled() && event.getDownTime() > pressed) {
            pressed = event.getDownTime();
            passing = !QuickMenu.shut() && !QuickMenu.show(this, home) && (home == null || !home.ayn());
        }
        return !passing;
    }

    @Override public void onAccessibilityEvent(AccessibilityEvent event) {}
    @Override public void onInterrupt() {}
}

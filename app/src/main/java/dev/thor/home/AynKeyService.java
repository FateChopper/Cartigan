package dev.thor.home;

import android.accessibilityservice.AccessibilityService;
import android.content.Intent;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.accessibility.AccessibilityEvent;
import java.lang.ref.WeakReference;

/** Opt-in. No window inspection, key logging or background launches.
 *  The activity and service share the main looper and the app's default process.
 */
public final class AynKeyService extends AccessibilityService {
    private static WeakReference<MainActivity> home = new WeakReference<>(null);
    private static AynKeyService connected;
    private final OutsideVolume volume = new OutsideVolume();
    private AynSignal signal = new AynSignal();
    private final ConsoleSleep sleep = new ConsoleSleep(this, AynKeyService::report, () -> {
        volume.close();
        signal = new AynSignal();
    });

    static String sleepState(MainActivity host) {
        return ConsoleSleep.status(host, connected == null ? null : connected.sleep);
    }

    static boolean sleepAction(MainActivity host, String choice) {
        if ("on".equals(choice) || "settings".equals(choice)) {
            if (connected == null) OutsideVolume.choose(host, OutsideVolume.ayn(host), OutsideVolume.optedIn(host));
            if ("on".equals(choice)) {
                ConsoleSleep.enable(host, true);
                if (connected != null) connected.sleep.connect();
            }
            host.reportSleep();
            return connected == null || "settings".equals(choice);
        }
        if ("off".equals(choice)) {
            ConsoleSleep.enable(host, false);
            if (connected != null) {
                connected.sleep.close();
                if (!active() && !OutsideVolume.optedIn(host)) connected.disableSelf();
            }
        } else if (connected != null) connected.sleep.action(choice);
        host.reportSleep();
        return false;
    }

    static void attach(MainActivity activity) {
        if (connected != null) connected.volume.close();
        home = new WeakReference<>(activity);
        activity.reportVolumeScope();
        activity.reportSleep();
        activity.reportAyn();
    }

    static void detach(MainActivity activity) {
        if (home.get() == activity) home.clear();
    }

    static boolean owns(MainActivity activity) {
        return home.get() == activity && active();
    }

    static boolean active() { return connected != null && OutsideVolume.ayn(connected); }

    static String scope(MainActivity host) {
        return !OutsideVolume.optedIn(host) ? "off" : connected == null ? "pending" : "on";
    }

    static boolean configure(MainActivity host, String choice) {
        boolean settings = connected == null;
        switch (choice) {
            case "ayn": OutsideVolume.choose(host, true, OutsideVolume.optedIn(host)); break;
            case "on": OutsideVolume.choose(host, OutsideVolume.ayn(host), true); break;
            case "off":
                OutsideVolume.choose(host, OutsideVolume.ayn(host), false);
                if (connected != null) {
                    connected.volume.close();
                    if (!active() && !ConsoleSleep.enabled(host)) connected.disableSelf();
                }
                settings = false;
                break;
            case "settings":
                if (connected == null) OutsideVolume.choose(host, OutsideVolume.ayn(host), OutsideVolume.optedIn(host));
                return true;
            case "status": host.reportVolumeScope(); return false;
            default: return false;
        }
        report();
        return settings;
    }

    static void restore() {
        if (connected == null) return;
        OutsideVolume.choose(connected, false, OutsideVolume.optedIn(connected));
        connected.signal = new AynSignal();
        if (!OutsideVolume.optedIn(connected) && !ConsoleSleep.enabled(connected)) connected.disableSelf();
        report();
    }

    private static void report() {
        MainActivity activity = home.get();
        if (activity != null) {
            activity.reportAyn();
            activity.reportVolumeScope();
            activity.reportSleep();
        }
    }

    @Override protected void onServiceConnected() {
        super.onServiceConnected();
        signal = new AynSignal();
        if (connected != null && connected != this) connected.disconnect();
        OutsideVolume.migrateAynChoice(this, true);
        connected = this;
        sleep.connect();
        report();
    }

    private void disconnect() {
        sleep.close();
        volume.close();
        if (connected == this) {
            connected = null;
            report();
        }
    }

    @Override public boolean onUnbind(Intent intent) {
        disconnect();
        return super.onUnbind(intent);
    }

    @Override public void onDestroy() {
        disconnect();
        super.onDestroy();
    }

    // An activity can remain resumed in multi-window while another app
    // takes input. Only inspect focus on Cartigan's own windows.
    static boolean localVolume() {
        MainActivity activity = home.get();
        return (activity != null && activity.hasWindowFocus()) || ShelfRocker.focused();
    }

    @Override protected boolean onKeyEvent(KeyEvent event) {
        if (connected != this) return false;
        if (ShelfRocker.volumeKey(event.getKeyCode())) {
            // Finish any press begun outside before considering a local one.
            if (volume.key(this, event, localVolume())) return true;
            // On some builds a physical rocker reaches the key filter but
            // never the activity. Reuse the focused window's own meter and
            // consume only events it handled. No accessibility overlay here.
            if (!OutsideVolume.optedIn(this) || !OutsideVolume.unlocked(this)) return false;
            MainActivity activity = home.get();
            if (activity != null && activity.hasWindowFocus()) return activity.filteredVolume(event);
            return ShelfRocker.filteredVolume(event);
        }
        if (event.getScanCode() != 194 || !active()) return false;
        InputDevice device = event.getDevice();
        if (device == null || !AynSignal.matches(event.getScanCode(), device.getName(), device.isExternal()))
            return false;

        // Consume both edges, including holds, while the shortcut is enabled.
        // Never bring Home over a game or redirect the dashboard to the lower screen.
        long downTime = event.getDownTime();
        if (signal.accept(event.getAction(), event.getRepeatCount(), event.isCanceled(), downTime)) {
            MainActivity activity = home.get();
            if (activity != null) activity.aynPressed(downTime);
        }
        return true;
    }

    @Override public void onAccessibilityEvent(AccessibilityEvent event) {}
    @Override public void onInterrupt() { volume.close(); sleep.interrupt(); }
}

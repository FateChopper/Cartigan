package dev.thor.home;

/** Thor reports both Home and AYN as HOME. The built-in AYN switch has its own scan code. */
final class AynSignal {
    private long heldSince = -1;

    static boolean matches(int scan, String deviceName, boolean external) {
        return scan == 194 && !external && "gpio-keys".equals(deviceName);
    }

    boolean accept(int action, int repeat, boolean canceled) {
        return accept(action, repeat, canceled, 0);
    }

    boolean accept(int action, int repeat, boolean canceled, long downTime) {
        if (canceled || action == 1) { // ACTION_UP or interruption
            if (downTime == heldSince) heldSince = -1;
            return false;
        }
        // A newer press recovers a lost release. A late UP belongs to its original press.
        if (action != 0 || repeat != 0 || downTime <= heldSince) return false;
        heldSince = downTime;
        return true;
    }
}

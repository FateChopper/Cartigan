package dev.thor.home;

/** Thor reports both Home and AYN as HOME. The built-in AYN switch has its own scan code. */
final class AynSignal {
    private boolean held;

    static boolean matches(int scan, String deviceName, boolean external) {
        return scan == 194 && !external && "gpio-keys".equals(deviceName);
    }

    boolean accept(int action, int repeat, boolean canceled) {
        if (canceled || action == 1) { // ACTION_UP or interruption
            held = false;
            return false;
        }
        if (action != 0 || repeat != 0 || held) return false;
        held = true;
        return true;
    }
}

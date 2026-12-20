"""Exercise the production AYN input filter on a desktop JDK. No Android device needed."""
from pathlib import Path
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
signal = root / 'app/src/main/java/dev/thor/home/AynSignal.java'
checks = """
package dev.thor.home;

final class AynSignalChecks {
    static final int DOWN = 0, UP = 1, MULTIPLE = 2;

    public static void main(String[] args) {
        assert AynSignal.matches(194, "gpio-keys", false);
        assert !AynSignal.matches(194, "gpio-keys", true) : "external device";
        for (String name : new String[]{null, "", "GPIO-KEYS", "gpio-keys ", "usb-gpio-keys", "keyboard"}) {
            assert !AynSignal.matches(194, name, false) : "device " + name;
        }
        for (int scan : new int[]{-1, 0, 102, 193, 195, 304}) {
            assert !AynSignal.matches(scan, "gpio-keys", false) : "scan " + scan;
        }

        AynSignal key = new AynSignal();
        assert !key.accept(UP, 0, false) : "orphan release";
        assert !key.accept(DOWN, 1, false) : "first observed event was a repeat";
        assert !key.accept(UP, 0, false);
        assert !key.accept(MULTIPLE, 0, false);
        assert !key.accept(DOWN, 0, true) : "canceled press";
        for (int i = 0; i < 100; i++) {
            assert key.accept(DOWN, 0, false) : "missed tap " + i;
            assert !key.accept(DOWN, 0, false) : "duplicate down";
            assert !key.accept(DOWN, 1, false) : "auto-repeat";
            assert !key.accept(DOWN, 50, false) : "held key";
            assert !key.accept(DOWN, 0, false) : "repeat cleared the latch";
            assert !key.accept(UP, 0, false) : "release triggered action";
        }
        assert key.accept(DOWN, 0, false);
        assert new AynSignal().accept(DOWN, 0, false) : "latch shared between instances";
        assert !key.accept(DOWN, 1, true) : "canceled repeat";
        assert key.accept(DOWN, 0, false) : "cancel did not release latch";
        assert !key.accept(UP, 0, true);
        assert key.accept(DOWN, 0, false) : "canceled release left key stuck";
    }
}
"""
with tempfile.TemporaryDirectory() as tmp:
    test = Path(tmp) / 'AynSignalChecks.java'
    test.write_text(checks)
    subprocess.run(['javac', '--release', '17', '-d', tmp, str(signal), str(test)], check=True)
    subprocess.run(['java', '-ea', '-cp', tmp, 'dev.thor.home.AynSignalChecks'], check=True)
print('PASS AYN device filter, 100 rapid taps, repeat suppression, cancellation and reconnect')

package dev.thor.cartigan;

/** Tries the numbers of Clocks.java without a device. Run it like PanelsCheck, with android.jar on the class path. */
public final class ClocksCheck {
    public static void main(String[] none) {
        same(Clocks.aim(3187200, 3187200, 82), 2613504, "a share of the full speed");
        same(Clocks.aim(2000000, 3187200, 82), 2000000, "never more than the device chose");
        same(Clocks.own(0, 0, 3187200), 3187200, "the first time");
        same(Clocks.own(3187200, 2613504, 2613504), 3187200, "from one level to the next");
        same(Clocks.own(3187200, 2613504, 1500000), 3187200, "heat is no choice");
        same(Clocks.own(2000000, 2000000, 3187200), 3187200, "another performance mode");
        System.out.println("ok");
    }

    private static void same(int is, int wanted, String what) {
        if (is != wanted) throw new AssertionError(what + ": " + is + ", not " + wanted);
    }
}

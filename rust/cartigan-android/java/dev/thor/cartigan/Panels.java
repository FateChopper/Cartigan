package dev.thor.cartigan;

import java.util.List;
import java.util.function.BooleanSupplier;

/**
 * Which screens belong to the device, and which of two is the lower one. Nothing here asks Android, so
 * it can be tried with the numbers of any handheld. Which of them Android calls the main one says
 * little: on the AYN Thor and the Retroid Pocket Duo it is the upper screen, on the Anbernic RG DS the
 * lower one.
 */
final class Panels {
    private Panels() {}

    /** What Android's `Display.getType` says. */
    static final int UNKNOWN = 0, INTERNAL = 1, EXTERNAL = 2, OVERLAY = 4;

    /**
     * One screen. `shows` says that Android lets an app open a second window there, and `fixed` that the
     * screen has a single resolution.
     */
    record Panel(int id, int width, int height, int type, boolean shows, boolean fixed) {
        /** Its size however it is turned. */
        int wide() { return Math.max(width, height); }

        int high() { return Math.min(width, height); }

        /** The lower screen of the Thor and of the ONEXSUGAR Sugar 1. */
        boolean isThor() { return wide() == 1240 && high() == 1080; }

        private float shape() { return wide() / (float) high(); }
    }

    /**
     * The other screen that is built in, besides the main one, or null. Some makers tell Android that it
     * is an external one. It still differs from a TV: it is small, squarer, and has only one resolution.
     * `handheld` says whether the device has buttons of its own, and is only asked if that decides.
     */
    static Panel second(Panel main, List<Panel> others, BooleanSupplier handheld) {
        Panel found = null;
        int best = 0;
        for (Panel panel : others) {
            boolean small = panel.fixed && panel.wide() * panel.high() <= 1280 * 960 && panel.shape() < 1.72f;
            int sure = panel.isThor() ? 3
                    : !panel.shows ? 0
                    : panel.type == INTERNAL ? 2
                    : small && (panel.type == UNKNOWN || panel.type == EXTERNAL || panel.type == OVERLAY) && handheld.getAsBoolean() ? 1 : 0;
            if (sure > best || sure > 0 && sure == best && panel.id < found.id) {
                found = panel;
                best = sure;
            }
        }
        return found;
    }

    /** The lower one of the two screens that are built in: the squarer one, then the smaller one, then the main one. */
    static Panel lower(Panel main, Panel second) {
        if (main.isThor() != second.isThor()) return main.isThor() ? main : second;
        if (Math.abs(main.shape() - second.shape()) > 0.02f) return main.shape() < second.shape() ? main : second;
        return second.wide() * second.high() < main.wide() * main.high() ? second : main;
    }
}

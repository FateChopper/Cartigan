package dev.thor.cartigan;

import dev.thor.cartigan.Panels.Panel;
import java.util.List;

/**
 * Tries Panels.java with the screens of real handhelds, without Android:
 * javac -d /tmp/panels java/dev/thor/cartigan/Panels.java checks/dev/thor/cartigan/PanelsCheck.java
 * and then java -cp /tmp/panels dev.thor.cartigan.PanelsCheck
 */
final class PanelsCheck {
    private static int done;

    /** The first screen is Android's main one. `second` and `lower` are numbers of screens, or -1 for none. */
    private static void is(String name, boolean handheld, int second, int lower, Panel... all) {
        Panel found = Panels.second(all[0], List.of(all).subList(1, all.length), () -> handheld);
        int id = found == null ? -1 : found.id(), low = found == null ? -1 : Panels.lower(all[0], found).id();
        if (id != second || low != lower) throw new AssertionError(name + ": second " + id + ", lower " + low);
        done++;
    }

    private static Panel main(int width, int height) { return new Panel(0, width, height, Panels.INTERNAL, false, true); }

    private static Panel other(int id, int width, int height, int type) { return new Panel(id, width, height, type, true, true); }

    private static Panel tv(int id, int width, int height) { return new Panel(id, width, height, Panels.EXTERNAL, true, false); }

    public static void main(String[] none) {
        int in = Panels.INTERNAL, out = Panels.EXTERNAL, unknown = Panels.UNKNOWN;
        for (int type : new int[] {in, out, unknown}) {
            // Reported by a device: the upper screen is the main one.
            is("AYN Thor", true, 4, 4, main(1920, 1080), other(4, 1080, 1240, type));
            is("Retroid Pocket Duo", true, 2, 2, main(1080, 1920), other(2, 1280, 960, type));
            is("AYANEO Pocket DS", true, 3, 3, main(1920, 1080), other(3, 1024, 768, type));
            // Reported by a device: the lower screen is the main one.
            is("Anbernic RG DS", true, 2, 0, main(640, 480), other(2, 640, 480, type));
            // Which one is the main one isn't known.
            is("Anbernic RG DDS", true, 2, 2, main(1200, 720), other(2, 960, 720, type));
            is("Anbernic RG DDS, the other way", true, 2, 0, main(960, 720), other(2, 1200, 720, type));
            is("ONEXSUGAR Sugar 1", true, 2, 2, main(2160, 1080), other(2, 1080, 1240, type));
            is("Thor and a TV", true, 4, 4, main(1920, 1080), tv(2, 3840, 2160), other(4, 1240, 1080, type));
            is("Duo and a TV", true, 2, 2, main(1920, 1080), tv(1, 1920, 1080), other(2, 1280, 960, type));
        }
        is("Thor with only its upper screen", true, -1, -1, main(1920, 1080));
        // As before: this size counts even without Android's word for a second window.
        is("Thor, nothing said", false, 4, 4, main(1920, 1080), new Panel(4, 1240, 1080, unknown, false, true));
        is("One screen and a TV", true, -1, -1, main(1920, 1080), tv(1, 1920, 1080));
        is("One screen and an old TV", true, -1, -1, main(1920, 1080), tv(1, 640, 480));
        is("One screen and a TV with one resolution", true, -1, -1, main(1920, 1080), other(1, 1280, 720, out));
        is("Phone and a small monitor", false, -1, -1, main(1080, 2400), other(1, 1024, 768, out));
        is("A cast", true, -1, -1, main(1920, 1080), other(1, 1280, 960, 3));
        is("Another app's own screen", true, -1, -1, main(1920, 1080), other(1, 1280, 960, 5));
        is("A screen that takes no second window", true, -1, -1, main(1920, 1080), new Panel(1, 1280, 960, in, false, true));
        System.out.println(done + " pairs of screens are right.");
    }
}

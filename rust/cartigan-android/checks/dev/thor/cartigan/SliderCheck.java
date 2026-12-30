package dev.thor.cartigan;

/** Tries the numbers of Glide.java without a device. Run it like PanelsCheck. */
final class SliderCheck {
    public static void main(String[] none) {
        moves();
        shows();
        holds();
        sizes();
        System.out.println("ok");
    }

    private static void moves() {
        Glide glide = new Glide(0.4f, false);
        near(glide.at(5), 0.4f, "it starts where it is");
        glide.go(0.6f, 10);
        float before = 0.4f;
        for (int frame = 0; frame <= 24; frame++) {
            float now = glide.at(10 + frame / 120.0);
            if (now < before - 1e-6f || now > 0.6001f) throw new AssertionError("it swings: " + now);
            before = now;
        }
        near(glide.at(10.2), 0.6f, "it arrives");
        if (glide.moves(10.21)) throw new AssertionError("it still moves");
        // A second press on the way goes on from there, without a jump.
        glide.go(0.8f, 11);
        float there = glide.at(11.05);
        glide.go(1, 11.05);
        near(glide.at(11.05), there, "no jump");
        near(glide.at(12), 1, "the last goal counts");
        Glide still = new Glide(0.4f, true);
        still.go(0.6f, 10);
        near(still.at(10), 0.6f, "no motion for a player who wants none");
    }

    private static void shows() {
        Glide glide = new Glide(1, false);
        glide.press(false, 3);
        near(glide.kick(3), 1, "a press shows at once");
        near(glide.shake(3.05), 0, "it only shakes at an end");
        glide.press(true, 4);
        if (glide.shake(4.05) == 0) throw new AssertionError("no shake at the end");
        near(glide.kick(4.31), 0, "and it stops");
        near(glide.shake(4.31), 0, "and it stands still");
    }

    private static void holds() {
        double before = Glide.pause(0), all = before;
        if (before < 0.25) throw new AssertionError("a short press must stay one step");
        for (int step = 1; step < 15; step++) {
            double pause = Glide.pause(step);
            if (pause > before || pause < 0.04) throw new AssertionError("pause " + step + ": " + pause);
            all += before = pause;
        }
        if (all > 1.6) throw new AssertionError("from silence to the loudest in " + all);
    }

    /** The same numbers as in alone.rs for one screen, and as a unit of the upper one of two. */
    private static void sizes() {
        float[][] one = {{1920, 1080, 1.728f}, {1280, 960, 1.536f}, {640, 480, 0.768f}, {720, 720, 0.86557f}, {1812, 2176, 1.98731f}, {1080, 2340, 1.64467f}};
        for (float[] size : one) near(Glide.unit(size[0], size[1], true), size[2], size[0] + " x " + size[1]);
        near(Glide.unit(1920, 1080, false), 1920 / 701f, "the Thor's upper screen");
    }

    private static void near(float is, float wanted, String what) {
        if (Math.abs(is - wanted) > 0.001f) throw new AssertionError(what + ": " + is + ", not " + wanted);
    }
}

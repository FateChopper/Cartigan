package dev.thor.cartigan;

/** Tries which rests count in Rest.java. Run it like ClocksCheck. */
final class RestCheck {
    public static void main(String[] none) {
        long night = 8 * 60 * 60_000;
        is(Rest.counts(80, 74, night), true, "a night");
        is(Rest.counts(80, 80, night), true, "a night that took nothing");
        is(Rest.counts(80, 74, 60_000), false, "a minute");
        is(Rest.counts(80, 95, night), false, "it was charged");
        is(Rest.counts(-1, 74, night), false, "it was on a cable");
        is(Rest.counts(80, 74, -night), false, "the device started again");
        System.out.println("ok");
    }

    private static void is(boolean is, boolean wanted, String what) {
        if (is != wanted) throw new AssertionError(what);
    }
}

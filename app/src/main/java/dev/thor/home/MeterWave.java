package dev.thor.home;

/** A short equalizer ripple. Retarget from the current frame, even on a long hold. */
final class MeterWave {
    private static final int TRAVEL_MS = 105, SETTLE_MS = 210;
    private long start = -SETTLE_MS;
    private float from, to, carry;

    void snap(int percent) {
        from = to = percent / 5f;
        start = -SETTLE_MS;
        carry = 0;
    }

    void move(int percent, long now, boolean opening) {
        float next = percent / 5f;
        from = opening ? Math.max(0, next - 3) : position(now);
        carry = opening ? 0 : strength(now);
        to = next;
        start = now;
    }

    boolean running(long now) { return now - start < SETTLE_MS; }

    float position(long now) {
        float rest = Math.max(0, 1 - (now - start) / (float) TRAVEL_MS);
        return to + (from - to) * rest * rest;
    }

    float strength(long now) {
        float age = (now - start) / (float) SETTLE_MS;
        if (age >= 1) return 0;
        if (age < .3f) return carry + (1 - carry) * age / .3f;
        float rest = (1 - age) / .7f;
        return rest * rest;
    }

    static float lift(int bar, float level, float strength) {
        float spread = Math.max(0, 1 - Math.abs(bar + .5f - level) / 3);
        return 6 * spread * spread * strength;
    }
}

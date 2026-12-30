package dev.thor.cartigan;

/**
 * A value on its way to another one, and what a volume shows right after a press, as in tween.rs and
 * mixer.rs. All times are seconds on one clock. It knows nothing of Android, see SliderCheck.
 */
final class Glide {
    /** How sharply a value heads for its target, and how long a slider takes. */
    private static final float PULL = 9, TIME = 0.2f, KICK = 0.3f;

    private final boolean still;
    private float from, to, speed;
    private double start = -1, moved = -1000;
    private boolean past;

    /** `still` for a player who wants no motion. */
    Glide(float value, boolean still) {
        from = to = value;
        this.still = still;
    }

    float goal() { return to; }

    float at(double now) { return state(now)[0]; }

    /** Heads for a new target from wherever it is now, and keeps its speed. */
    void go(float goal, double now) {
        if (goal == to) return;
        float[] own = state(now);
        from = own[0];
        to = goal;
        speed = held(from, own[1] * TIME, to);
        start = still ? -1 : now;
    }

    /** A press moved it, or wanted to go past its end. */
    void press(boolean beyond, double now) {
        moved = now;
        past = beyond;
    }

    /** How much it still shows that press, from 1 to 0. */
    float kick(double now) {
        float since = (float) (now - moved);
        return still || since < 0 ? 0 : Math.max(0, 1 - since / KICK);
    }

    /** How far it shakes because it can't go on, from -1 to 1. */
    float shake(double now) {
        float kick = kick(now);
        return past ? kick * (float) Math.sin(kick * 14) : 0;
    }

    boolean moves(double now) { return now - start < TIME || kick(now) > 0; }

    /** The value, and its speed in a second. */
    private float[] state(double now) {
        float t = (float) Math.max(0, (now - start) / TIME);
        if (start < 0 || t >= 1) return new float[] {to, 0};
        // A spring that never swings past its goal, and really arrives.
        float gap = from - to, push = speed + PULL * gap, fade = (float) Math.exp(-PULL * t);
        float rest = (gap + push) * (float) Math.exp(-PULL);
        return new float[] {to + (gap + push * t) * fade - rest * t * t * t,
                ((push - PULL * (gap + push * t)) * fade - 3 * rest * t * t) / TIME};
    }

    private static float held(float from, float speed, float to) {
        float limit = PULL * (to - from);
        return limit > 0 ? Math.min(speed, limit) : Math.max(speed, limit);
    }

    static float ease(float t) {
        float left = 1 - Math.max(0, Math.min(1, t));
        return 1 - left * left * left;
    }

    // A held button ------------------------------------------------------------------------------

    /** Seconds until a held button goes on, and then between its steps, which get closer. */
    static double pause(int steps) { return steps == 0 ? 0.32 : Math.max(0.045, 0.11 - 0.009 * steps); }

    // Size ---------------------------------------------------------------------------------------

    /** The units of bar_unit in mixer.rs: pixels in one of them on a screen of its own, or on the only one. */
    static float unit(float w, float h, boolean alone) {
        if (!alone) return Math.min(w / (w >= 1.6f * h ? 701 : Math.max(394 * w / h, 560)), h / 394);
        if (w >= 0.95f * h) return Math.min(0.44f * w / 366, 0.56f * h / 350);
        float high = Math.round(Math.min(0.6f * w, 0.36f * h)), t = Math.max(0, Math.min(1, (w / high - 1.1f) / 0.5f));
        return Math.min(w / 366, high / (426 - 32 * t * t * (3 - 2 * t)));
    }
}

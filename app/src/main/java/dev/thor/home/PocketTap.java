package dev.thor.home;

/** Own a pointer only while one displayed, stable binding is under it. Main thread. */
final class PocketTap {
    private int generation;
    private long shown = -1;
    private Object owner;
    private int binding, finger;
    private float x, y;
    private long started;

    int invalidate() {
        shown = -1;
        owner = null;
        return ++generation;
    }

    void presented(int frame, long now) {
        if (frame == generation && shown < 0) shown = now;
    }

    int generation() { return generation; }
    boolean ready() { return shown >= 0; }

    static boolean timely(long when, long now, int timeout) {
        return now >= when && now - when < Math.min(500, timeout);
    }

    boolean fresh(long when, long now, int timeout) {
        return ready() && when >= shown && now >= when && now - when < timeout;
    }

    void cancel(Object tile) {
        if (owner == tile) owner = null;
    }

    boolean press(Object tile, int token, int pointer, long down, long now, int timeout, float u, float v) {
        owner = null;
        if (!timely(down, now, timeout) || !fresh(down, now, timeout)) return false;
        owner = tile;
        binding = token;
        finger = pointer;
        started = down;
        x = u;
        y = v;
        return true;
    }

    boolean track(Object tile, int token, int pointer, long down, long now, int timeout,
                  float u, float v, int slop, boolean release) {
        if (owner == null || owner != tile) return false;
        float dx = x-u, dy = y-v;
        boolean valid = token == binding && pointer == finger && started == down &&
            fresh(down, now, timeout) && dx*dx + dy*dy <= slop*slop;
        if (release || !valid) owner = null;
        return valid;
    }
}

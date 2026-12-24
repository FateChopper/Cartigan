package dev.thor.cartigan;

/** Everything the Rust library offers. Any thread may call these unless noted. */
final class Native {
    static final int UP = 0, DOWN = 1, LEFT = 2, RIGHT = 3, A = 4, B = 5, X = 6, Y = 7,
            L1 = 8, R1 = 9, L2 = 10, R2 = 11, START = 12, SELECT = 13;

    static { System.loadLibrary("cartigan_android"); }

    private Native() {}

    /** Seconds on a clock that runs until the device restarts, also while it sleeps. */
    static double now() { return android.os.SystemClock.elapsedRealtimeNanos() / 1e9; }

    static native void start(String root, int boot, double now);

    /** These three belong to the drawing thread of one screen: 0 is upper, 1 is lower. */
    static native String surfaceCreated(int screen);
    static native void surfaceChanged(int screen, int width, int height);
    static native double draw(int screen, double now);

    static native long revision();
    static native void button(int button, boolean down, double now);
    static native void touch(int screen, int phase, float x, float y, double now);
    static native void stick(float x, float y, float seconds, double now);
    static native void type(int character, double now);
    static native void front(boolean pressed, boolean rebuilt, double now);
    static native void sleep(boolean asleep, double now);
    static native boolean wanted(int launch);
    static native void started(int launch);
    static native void letGo();
    static native void checked(int launch, String problem, double now);
    static native void launchFailed(int launch, String reason, double now);
    static native void say(String message, double now);
    static native void status(String clock, int battery, boolean charging);
    static native void setApps(String[] rows);
    static native void manualOpened(int pages, double now);
    static native boolean swapped();
    static native String effects();
    static native boolean save();
    static native short[] sound(int index);
    static native String path(String document);
    static native String nextPicture();
    static native void putPicture(String key, int width, int height, byte[] pixels);
    static native void scan(Folders folders, String[] trees, double now, long date);
}

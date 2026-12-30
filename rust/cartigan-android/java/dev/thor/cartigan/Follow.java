package dev.thor.cartigan;

import android.os.Handler;
import android.os.HandlerThread;
import android.os.Process;

/**
 * Asks the running game for its map, a few times a second and only while there is one. The questions
 * go to RetroArch on this device, and nowhere else. Rust does the asking, here is only its thread.
 */
final class Follow {
    private final Runnable settled;
    private HandlerThread worker;
    private Handler thread;

    Follow(Runnable settled) { this.settled = settled; }

    /** Main thread. Whether Rust has a game to follow now. */
    void follow(boolean on) {
        // One round at a time: what still waits belongs to the game before.
        if (thread != null) thread.removeCallbacksAndMessages(null);
        if (!on) {
            close();
            return;
        }
        if (worker == null) {
            worker = new HandlerThread("follow", Process.THREAD_PRIORITY_BACKGROUND);
            worker.start();
            thread = new Handler(worker.getLooper());
        }
        Handler own = thread;
        own.post(() -> look(own));
    }

    /** Main thread. */
    void close() {
        if (worker != null) worker.quitSafely();
        worker = null;
        thread = null;
    }

    private void look(Handler own) {
        long before = Native.revision();
        double next = Native.followOnce(Native.now());
        // Most answers change nothing, and then no screen has to draw.
        if (Native.revision() != before) settled.run();
        if (next < 0) return;
        // If another round was asked for just now, there still is only one.
        own.removeCallbacksAndMessages(null);
        own.postDelayed(() -> look(own), (long) (next * 1000));
    }
}

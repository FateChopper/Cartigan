package dev.thor.home;

import android.view.MotionEvent;

/** Relative gestures only. Never convert a finger lift after scrolling into a click. */
final class BrowserPadMotion {
    private final float threshold;
    private final BrowserDeck.Target target;
    private int fingers;
    private float lastX, lastY;
    private boolean scroll, dragged;

    BrowserPadMotion(BrowserDeck.Target target, int slop) {
        this.target = target;
        threshold = (float)slop * slop;
    }

    boolean active() { return fingers != 0; }
    void cancel() { fingers = 0; }

    // True requests a click through View.performClick for accessibility.
    boolean input(MotionEvent e, float stripStart) {
        int action = e.getActionMasked();
        if (action == MotionEvent.ACTION_DOWN) {
            fingers = 1;
            scroll = e.getX() >= stripStart;
        } else if (action == MotionEvent.ACTION_POINTER_DOWN && fingers == 1) {
            fingers = 2;
            scroll = true;
        } else if (action != MotionEvent.ACTION_MOVE && action != MotionEvent.ACTION_UP) {
            // After either scrolling finger lifts, wait for a fresh down.
            cancel();
            return false;
        }
        if (!active() || fingers != e.getPointerCount()) {
            cancel();
            return false;
        }
        float x = e.getX();
        float y = fingers == 2 ? (e.getY() + e.getY(1)) / 2 : e.getY();
        if (action == MotionEvent.ACTION_DOWN || action == MotionEvent.ACTION_POINTER_DOWN) {
            lastX = x;
            lastY = y;
            dragged = false;
            return false;
        }
        float dx = x - lastX, dy = y - lastY;
        if (dragged || dx * dx + dy * dy > threshold) {
            dragged = true;
            lastX = x;
            lastY = y;
            if (scroll) {
                if (dy != 0) target.scroll(-dy);
            } else if (dx != 0 || dy != 0) {
                target.move(dx, dy);
            }
        }
        if (action != MotionEvent.ACTION_UP) return false;
        cancel();
        return !scroll && !dragged;
    }
}

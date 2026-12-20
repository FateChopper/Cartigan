package dev.thor.home;

import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import java.util.function.BooleanSupplier;
import java.util.function.IntConsumer;

import static android.view.KeyEvent.*;
import static android.view.MotionEvent.AXIS_HAT_X;
import static android.view.MotionEvent.AXIS_HAT_Y;

/** A single directional owner. Accepts either stick or hat without synthesizing key events. */
final class PocketNavigator {
    private static final int KEY = -1;
    private final Handler main = new Handler(Looper.getMainLooper());
    private final Runnable repeat = this::step;
    private final BooleanSupplier active;
    private final IntConsumer move;
    private int device, axis, direction;
    private int suppressedDevice, suppressedHat;
    private long released = -100;
    private int lastHat, lastDevice, lastAxis;
    private boolean waitForCenter;
    private int waitingDevice;

    PocketNavigator(BooleanSupplier active, IntConsumer move) {
        this.active = active;
        this.move = move;
    }

    private void stop() {
        main.removeCallbacks(repeat);
        direction = 0;
    }

    void reset() {
        if (direction != 0 && axis != KEY) {
            waitingDevice = device;
            waitForCenter = true;
        }
        stop();
        // A held digital press can keep reporting its duplicate hat after focus returns.
        // Keep that hat blocked until the axis centers or changes direction.
        lastHat = 0;
    }

    private void step() {
        if (direction == 0 || axis == KEY) return;
        if (!active.getAsBoolean() || InputDevice.getDevice(device) == null) {
            reset();
            return;
        }
        move.accept(direction);
        main.postDelayed(repeat, 116);
    }

    // When a pad sends both keys and a hat, let Android's key stream own repeats.
    boolean key(KeyEvent e, long focusedAt) {
        int d = e.getKeyCode();
        if (d != KEYCODE_DPAD_UP && d != KEYCODE_DPAD_DOWN &&
                d != KEYCODE_DPAD_LEFT && d != KEYCODE_DPAD_RIGHT) return false;
        int id = e.getDeviceId();
        boolean same = direction == d && device == id;
        if (e.getAction() == ACTION_UP) {
            if (same && axis == KEY) {
                remember(id, d);
                stop();
            }
            return true;
        }
        if (e.getAction() != ACTION_DOWN || !active.getAsBoolean() || e.getDownTime() < focusedAt ||
                !fresh(e.getEventTime())) return true;
        if (e.getRepeatCount() != 0) {
            if (same && axis == KEY) move.accept(d);
            return true;
        }
        boolean echo = (same && axis == AXIS_HAT_X) || (lastAxis == AXIS_HAT_X && trailing(id, d));
        if (same && axis == AXIS_HAT_X) suppress(id,d);
        stop();
        device = id;
        axis = KEY;
        direction = d;
        lastHat = 0;
        if (!echo) move.accept(d);
        return true;
    }

    private static boolean fresh(long time) {
        long age = SystemClock.uptimeMillis() - time;
        return age >= 0 && age < 500;
    }

    private void remember(int id, int d) {
        lastDevice = id;
        lastHat = d;
        lastAxis = axis;
        released = SystemClock.uptimeMillis();
    }

    private boolean trailing(int id, int d) {
        return lastDevice == id && d == lastHat && SystemClock.uptimeMillis() - released < 45;
    }

    private void suppress(int id, int d) {
        suppressedDevice = id;
        suppressedHat = d;
    }

    private int vector(MotionEvent e, int a, int b) {
        float x = e.getAxisValue(a), y = e.getAxisValue(b);
        if (!Float.isFinite(x) || !Float.isFinite(y)) return 0;
        float ax = Math.abs(x), ay = Math.abs(y);
        int horizontal = x < 0 ? KEYCODE_DPAD_LEFT : KEYCODE_DPAD_RIGHT;
        int vertical = y < 0 ? KEYCODE_DPAD_UP : KEYCODE_DPAD_DOWN;
        if (device == e.getDeviceId() && axis == a) {
            if (direction == horizontal && ax >= .34f && ax + .14f >= ay) return horizontal;
            if (direction == vertical && ay >= .34f && ay + .14f >= ax) return vertical;
        }
        return Math.max(ax, ay) < .62f ? 0 : ax >= ay ? horizontal : vertical;
    }

    boolean motion(MotionEvent e, long focusedAt) {
        if (!e.isFromSource(InputDevice.SOURCE_CLASS_JOYSTICK)) return false;
        int id = e.getDeviceId();
        if (e.getActionMasked() == MotionEvent.ACTION_CANCEL) {
            if (device == id) stop();
            if (suppressedDevice == id) suppressedHat = 0;
            if (waitingDevice == id) waitForCenter = false;
            return true;
        }
        if (e.getActionMasked() != MotionEvent.ACTION_MOVE) return false;
        int source = AXIS_HAT_X;
        int d = vector(e, source, AXIS_HAT_Y);
        if (id == suppressedDevice && suppressedHat != d) suppressedHat = 0;
        if (d != 0 && id == suppressedDevice && d == suppressedHat) return true;
        if (d == 0) {
            source = MotionEvent.AXIS_X;
            d = vector(e, source, MotionEvent.AXIS_Y);
        }
        if (d == 0) {
            source = MotionEvent.AXIS_Z;
            d = vector(e, source, MotionEvent.AXIS_RZ);
        }
        if (d == 0) {
            if (waitingDevice == id) waitForCenter = false;
            if (device == id && direction != 0 && axis != KEY) {
                if (axis == AXIS_HAT_X) remember(id, direction);
                stop();
            }
            return true;
        }
        if (!active.getAsBoolean() || e.getEventTime() < focusedAt || !fresh(e.getEventTime())) {
            if (device == id && axis != KEY) stop();
            waitingDevice = id;
            waitForCenter = true;
            return true;
        }
        if (waitForCenter && waitingDevice == id) return true;
        boolean same = device == id && direction == d;
        if (source == AXIS_HAT_X && ((same && axis == KEY) || (lastAxis == KEY && trailing(id, d)))) {
            suppress(id,d);
            return true;
        }
        if (same && axis == source) return true;
        stop();
        axis = source;
        device = id;
        direction = d;
        if (!same) move.accept(d);
        main.postDelayed(repeat, 330);
        return true;
    }
}

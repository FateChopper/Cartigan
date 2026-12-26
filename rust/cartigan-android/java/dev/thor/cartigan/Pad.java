package dev.thor.cartigan;

import android.os.Handler;
import android.os.Looper;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;

/** Turns controller events into Cartigan's buttons, with steady repeats for directions. */
final class Pad {
    private static final int FIRST_REPEAT = 320, REPEAT = 85, STICK_STEP = 16;
    private final Runnable settled;
    private final Handler main = new Handler(Looper.getMainLooper());
    private int direction = -1;
    private float turnX, turnY;
    private final Runnable repeat = this::repeat;
    private final Runnable turning = this::turn;

    private final Surf surf;

    Pad(Runnable settled, Surf surf) {
        this.settled = settled;
        this.surf = surf;
    }

    private static int button(int code) {
        return switch (code) {
            case KeyEvent.KEYCODE_DPAD_UP -> Native.UP;
            case KeyEvent.KEYCODE_DPAD_DOWN -> Native.DOWN;
            case KeyEvent.KEYCODE_DPAD_LEFT -> Native.LEFT;
            case KeyEvent.KEYCODE_DPAD_RIGHT -> Native.RIGHT;
            case KeyEvent.KEYCODE_BUTTON_A, KeyEvent.KEYCODE_DPAD_CENTER, KeyEvent.KEYCODE_ENTER -> Native.A;
            case KeyEvent.KEYCODE_BUTTON_B, KeyEvent.KEYCODE_BACK, KeyEvent.KEYCODE_ESCAPE -> Native.B;
            case KeyEvent.KEYCODE_BUTTON_X -> Native.X;
            case KeyEvent.KEYCODE_BUTTON_Y -> Native.Y;
            case KeyEvent.KEYCODE_BUTTON_L1 -> Native.L1;
            case KeyEvent.KEYCODE_BUTTON_R1 -> Native.R1;
            case KeyEvent.KEYCODE_BUTTON_L2 -> Native.L2;
            case KeyEvent.KEYCODE_BUTTON_R2 -> Native.R2;
            case KeyEvent.KEYCODE_BUTTON_START, KeyEvent.KEYCODE_MENU -> Native.START;
            case KeyEvent.KEYCODE_BUTTON_SELECT -> Native.SELECT;
            case KeyEvent.KEYCODE_BUTTON_THUMBR -> Native.R3;
            case KeyEvent.KEYCODE_BUTTON_THUMBL -> Native.L3;
            default -> -1;
        };
    }

    boolean key(KeyEvent event) {
        int button = button(event.getKeyCode());
        boolean down = event.getAction() == KeyEvent.ACTION_DOWN;
        if (button < 0) {
            int typed = event.getUnicodeChar();
            if (!down || typed <= 0 || event.isCtrlPressed() || Character.isISOControl(typed)) return false;
            Native.type(typed, Native.now());
            settled.run();
            return true;
        }
        if (button <= Native.RIGHT) {
            if (event.getRepeatCount() == 0) point(down ? button : direction == button ? -1 : direction);
            return true;
        }
        if (button == Native.L2 || button == Native.R2) keyTriggers = true;
        if (event.getRepeatCount() == 0) {
            if (event.isCanceled()) Native.letGo();
            else Native.button(button, down, Native.now());
            settled.run();
        }
        return true;
    }

    boolean motion(MotionEvent event) {
        if (!event.isFromSource(InputDevice.SOURCE_JOYSTICK) || event.getAction() != MotionEvent.ACTION_MOVE) return false;
        // A website has the sticks for itself.
        boolean page = surf.steers();
        if (page) surf.sticks(rest(event.getAxisValue(MotionEvent.AXIS_X)), rest(event.getAxisValue(MotionEvent.AXIS_Y)),
                rest(event.getAxisValue(MotionEvent.AXIS_RZ)));
        float x = strongest(event, MotionEvent.AXIS_HAT_X, page ? MotionEvent.AXIS_HAT_X : MotionEvent.AXIS_X);
        float y = strongest(event, MotionEvent.AXIS_HAT_Y, page ? MotionEvent.AXIS_HAT_Y : MotionEvent.AXIS_Y);
        // Leaving a direction takes less than entering it, so a resting thumb doesn't flicker.
        float limit = direction < 0 ? 0.6f : 0.4f;
        int next = -1;
        if (Math.abs(x) >= limit || Math.abs(y) >= limit) {
            if (Math.abs(x) > Math.abs(y)) next = x < 0 ? Native.LEFT : Native.RIGHT;
            else next = y < 0 ? Native.UP : Native.DOWN;
        }
        if (next >= 0 || stickHeld) point(next);
        stickHeld = next >= 0;

        if (!keyTriggers) {
            pulled[0] = trigger(Native.L2, pulled[0], strongest(event, MotionEvent.AXIS_LTRIGGER, MotionEvent.AXIS_BRAKE));
            pulled[1] = trigger(Native.R2, pulled[1], strongest(event, MotionEvent.AXIS_RTRIGGER, MotionEvent.AXIS_GAS));
        }

        boolean still = turnX == 0 && turnY == 0;
        turnX = page ? 0 : rest(event.getAxisValue(MotionEvent.AXIS_Z));
        turnY = page ? 0 : rest(event.getAxisValue(MotionEvent.AXIS_RZ));
        if (still && (turnX != 0 || turnY != 0)) main.post(turning);
        return true;
    }

    private boolean stickHeld;
    /** The triggers also arrive as keys, so their positions are ignored. */
    private boolean keyTriggers;
    private final boolean[] pulled = new boolean[2];

    private boolean trigger(int button, boolean was, float position) {
        boolean now = position > (was ? 0.3f : 0.6f);
        if (now != was) {
            Native.button(button, now, Native.now());
            settled.run();
        }
        return now;
    }

    private static float rest(float value) { return Math.abs(value) < 0.15f ? 0 : value; }

    private static float strongest(MotionEvent event, int first, int second) {
        float a = event.getAxisValue(first), b = event.getAxisValue(second);
        return Math.abs(a) > Math.abs(b) ? a : b;
    }

    private void point(int next) {
        if (next == direction) return;
        main.removeCallbacks(repeat);
        direction = next;
        if (next < 0) return;
        press();
        main.postDelayed(repeat, FIRST_REPEAT);
    }

    private void press() {
        Native.button(direction, true, Native.now());
        settled.run();
    }

    private void repeat() {
        if (direction < 0) return;
        press();
        main.postDelayed(repeat, REPEAT);
    }

    private void turn() {
        if (turnX == 0 && turnY == 0) return;
        Native.stick(turnX, turnY, Native.now());
        settled.run();
        main.postDelayed(turning, STICK_STEP);
    }

    /** Lets go of everything. Without this a direction held while a game starts would never stop. */
    void release() {
        Native.letGo();
        main.removeCallbacks(repeat);
        main.removeCallbacks(turning);
        direction = -1;
        stickHeld = false;
        turnX = turnY = 0;
    }
}

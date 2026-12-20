package dev.thor.home;

import android.app.Dialog;
import android.content.DialogInterface;
import android.view.KeyEvent;
import android.view.View;
import android.widget.Button;

/** A dialog owns only the presses that began in that dialog. */
final class DialogButtons implements DialogInterface.OnKeyListener {
    private int key, device;
    private long downTime;
    private Button armed;

    private void reset() {
        if (armed != null) armed.setPressed(false);
        armed = null;
        key = 0;
    }

    @Override public boolean onKey(DialogInterface target, int code, KeyEvent event) {
        if (!(target instanceof Dialog)) return false;
        Dialog dialog = (Dialog) target;
        boolean down = event.getAction() == KeyEvent.ACTION_DOWN;
        if (code == KeyEvent.KEYCODE_BUTTON_A && key != code &&
                !(dialog.getCurrentFocus() instanceof Button)) return false;
        if (code != KeyEvent.KEYCODE_BUTTON_A && code != KeyEvent.KEYCODE_BUTTON_B) {
            if (down) reset();
            return false;
        }
        if (down && event.getRepeatCount() == 0) {
            reset();
            if (!dialog.isShowing()) return true;
            if (code == KeyEvent.KEYCODE_BUTTON_A) {
                View view = dialog.getCurrentFocus();
                if (!(view instanceof Button)) return false;
                if (!view.isEnabled() || !view.hasWindowFocus()) return true;
                armed = (Button) view;
                armed.setPressed(true);
            }
            key = code;
            device = event.getDeviceId();
            downTime = event.getDownTime();
        } else if (event.getAction() == KeyEvent.ACTION_UP && key == code &&
                device == event.getDeviceId() && downTime == event.getDownTime()) {
            Button origin = armed;
            reset();
            if (event.isCanceled() || !dialog.isShowing() ||
                    !dialog.getWindow().getDecorView().hasWindowFocus()) return true;
            if (code == KeyEvent.KEYCODE_BUTTON_B) dialog.cancel();
            else if (origin != null && dialog.getCurrentFocus() == origin &&
                    origin.isEnabled() && origin.isShown()) origin.performClick();
        }
        return true;
    }
}

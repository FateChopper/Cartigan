package dev.thor.home;

import android.app.Activity;
import android.graphics.Insets;
import android.graphics.Rect;
import android.os.Build;
import android.os.Bundle;
import android.os.SystemClock;
import android.text.InputType;
import android.util.Log;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodInfo;
import android.view.inputmethod.InputMethodManager;
import android.widget.EditText;

/** A separate app's ordinary text field. The host taps one visible key after TAP. */
public final class TypingActivity extends Activity {
    private static final String TAG = "CartiganTyping";
    private final Runnable sample = this::poll;
    private EditText field;
    private InputMethodManager ime;
    private long started, visibleSince, lastRestart, tapAt, enteredAt;
    private int restarts;
    private boolean requested;

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        if (Build.VERSION.SDK_INT != 35 ||
                !("ranchu".equals(Build.HARDWARE) || "goldfish".equals(Build.HARDWARE))) {
            result("FAIL_DEVICE");
            return;
        }
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON |
                WindowManager.LayoutParams.FLAG_SECURE);
        ime = getSystemService(InputMethodManager.class);
        field = new EditText(this);
        field.setSingleLine(true);
        field.setInputType(InputType.TYPE_CLASS_TEXT);
        field.setImeOptions(EditorInfo.IME_ACTION_DONE | EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING);
        field.setSaveEnabled(false);
        field.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
        field.setImportantForContentCapture(View.IMPORTANT_FOR_CONTENT_CAPTURE_NO);
        setContentView(field);
        field.requestFocusFromTouch();
        started = SystemClock.uptimeMillis();
        field.post(sample);
    }

    private boolean selected() {
        InputMethodInfo current = ime.getCurrentInputMethodInfo();
        return current != null && "dev.thor.home.CartiganIme".equals(current.getComponent().getClassName());
    }

    private void poll() {
        long now = SystemClock.uptimeMillis();
        if (tapAt == 0 && now - started > 50_000) { result("FAIL_SHOW"); return; }
        if (!requested && field.hasWindowFocus() && field.hasFocus()) {
            if (!selected()) { result("FAIL_SELECTION"); return; }
            // Never show again after a restart. That would mask an early dismissal.
            field.getWindowInsetsController().show(WindowInsets.Type.ime());
            requested = true;
        }
        WindowInsets insets = field.getRootWindowInsets();
        if (requested && insets != null) {
            Rect bounds = getWindowManager().getCurrentWindowMetrics().getBounds();
            Insets safe = insets.getInsets(WindowInsets.Type.navigationBars() | WindowInsets.Type.displayCutout());
            int height = insets.getInsets(WindowInsets.Type.ime()).bottom - safe.bottom;
            boolean visible = insets.isVisible(WindowInsets.Type.ime()) &&
                    height >= Math.min(96 * getResources().getDisplayMetrics().density, bounds.height() / 4f);
            if (visibleSince != 0 && (!visible || !field.hasWindowFocus() || !field.hasFocus())) {
                result("FAIL_COLLAPSED");
                return;
            }
            if (visible) {
                if (visibleSince == 0) visibleSince = lastRestart = now;
                if (tapAt == 0 && field.length() != 0) { result("FAIL_EARLY_INPUT"); return; }
                if (restarts < 3 && now - lastRestart >= 600) {
                    ime.restartInput(field);
                    restarts++;
                    lastRestart = now;
                } else if (restarts == 3 && tapAt == 0 && now - lastRestart >= 30_000) {
                    if (!selected()) { result("FAIL_SELECTION"); return; }
                    // KeyDeck centers its five rows. Tap the fifth key of the middle row.
                    int width = bounds.width() - safe.left - safe.right;
                    float unit = Math.min(width * .0976f, height * .39f);
                    int x = bounds.left + safe.left + Math.round((width - unit) / 2);
                    int y = bounds.bottom - safe.bottom - height / 2;
                    tapAt = now;
                    Log.i(TAG, "TAP " + x + " " + y);
                } else if (tapAt != 0) {
                    if (field.length() == 1 && enteredAt == 0) enteredAt = now;
                    if (field.length() > 1 || (enteredAt != 0 && field.length() == 0)) {
                        result("FAIL_EDIT");
                        return;
                    }
                    if (enteredAt != 0 && now - enteredAt >= 500) {
                        result(selected() ? "PASS" : "FAIL_SELECTION");
                        return;
                    }
                }
            }
        }
        if (tapAt != 0 && now - tapAt > 12_000) { result("FAIL_NO_INPUT"); return; }
        field.postDelayed(sample, 100);
    }

    private void result(String code) {
        Log.i(TAG, code);
        finish();
    }

    @Override protected void onDestroy() {
        if (field != null) field.removeCallbacks(sample);
        super.onDestroy();
    }
}

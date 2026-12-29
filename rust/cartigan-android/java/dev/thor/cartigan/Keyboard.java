package dev.thor.cartigan;

import android.accessibilityservice.AccessibilityService;
import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.PixelFormat;
import android.hardware.display.DisplayManager;
import android.inputmethodservice.InputMethodService;
import android.os.Handler;
import android.os.Looper;
import android.text.InputType;
import android.view.Display;
import android.view.Gravity;
import android.view.InputDevice;
import android.view.KeyCharacterMap;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;

/**
 * Cartigan's keyboard for every app, after the player turns it on in Android's settings. While an app
 * on the upper screen asks for text it stands on the lower one, so it hides nothing. That window
 * belongs to the AYN button's service. Without it, the keyboard is where Android puts keyboards.
 *
 * Whatever goes through here goes to the app that asked and nowhere else. It is never kept, logged,
 * learned from or sent.
 */
public final class Keyboard extends InputMethodService implements Keys.Owner, DisplayManager.DisplayListener {
    private static Keyboard running;
    private static final long SLOW = 330, FAST = 80;

    private final Handler main = new Handler(Looper.getMainLooper());
    private EditorInfo field = new EditorInfo();
    /** The one that shows, wherever it is. */
    private Keys keys;
    /** On the lower screen, or null. */
    private Keys below;
    /** What the stick or the D-pad does, for a controller that reports them as axes. */
    private int wayX, wayY;
    /** A trigger counts once per pull, whether it comes as a button, as an axis or as both. */
    private boolean pulledLeft, pulledRight;
    /** The buttons that went down here. The app gets the end of every other one. */
    private final java.util.Set<Integer> down = new java.util.HashSet<>();
    /** Where the cursor is, or -1 if the app doesn't tell. */
    private int start = -1, end = -1;
    /** The word that the suggestions are for. */
    private String part = "";
    /** How often in a row this app took too long to tell what is written. */
    private int slow;
    private final Runnable asking = this::ask;
    private final Runnable again = new Runnable() {
        @Override public void run() {
            if (keys == null || wayX == 0 && wayY == 0) return;
            keys.move(wayX, wayY);
            main.postDelayed(this, FAST);
        }
    };

    /** 0 while it is off, 1 while it is on but another one is chosen, and 2 while it is in use. */
    static int state(Context context) {
        String chosen = android.provider.Settings.Secure.getString(context.getContentResolver(), android.provider.Settings.Secure.DEFAULT_INPUT_METHOD);
        if (chosen != null && chosen.startsWith(context.getPackageName() + "/")) return 2;
        for (android.view.inputmethod.InputMethodInfo info : context.getSystemService(InputMethodManager.class).getEnabledInputMethodList()) {
            if (info.getPackageName().equals(context.getPackageName())) return 1;
        }
        return 0;
    }

    private Haptics haptics;

    @Override public void feel(int kind, float force, int touch, int strength) {
        if (haptics == null) haptics = new Haptics(this);
        haptics.key(kind, force, touch, strength);
    }

    @Override public void onCreate() {
        super.onCreate();
        running = this;
        Displays.manager(this).registerDisplayListener(this, main);
    }

    static boolean runs() {
        return running != null;
    }

    /** What stood on the lower screen went away with the service of the AYN button. */
    static void replace() {
        if (running != null && running.below != null) running.place();
    }

    @Override public void onDisplayAdded(int id) {}
    @Override public void onDisplayRemoved(int id) { onDisplayChanged(id); }

    @Override public void onDisplayChanged(int id) {
        if (below != null && lower() == null) place();
    }

    /**
     * The Thor's own buttons can count as a keyboard. Android then keeps every other one away, unless
     * the player finds a switch for that. Whoever chose this keyboard wants to see it.
     */
    @Override public boolean onEvaluateInputViewShown() {
        super.onEvaluateInputViewShown();
        return true;
    }

    @Override public boolean onShowInputRequested(int flags, boolean configChange) {
        return true;
    }

    /** Shown for an app that has no text field of its own, so nothing began yet. */
    @Override public void onWindowShown() {
        super.onWindowShown();
        if (keys != null) return;
        EditorInfo info = getCurrentInputEditorInfo();
        field = info == null ? new EditorInfo() : info;
        start = end = -1;
        place();
    }

    /** In use from now on, without a page of Android. Only the AYN button's service may do that. */
    static boolean choose(Context context) {
        if (state(context) == 2) return true;
        AccessibilityService service = AynKeys.service();
        if (service == null || android.os.Build.VERSION.SDK_INT < 30) return false;
        String name = new android.content.ComponentName(context, Keyboard.class).flattenToShortString();
        AccessibilityService.SoftKeyboardController boards = service.getSoftKeyboardController();
        try {
            if (state(context) == 0 && (android.os.Build.VERSION.SDK_INT < 33 || boards.setInputMethodEnabled(name, true)
                    != AccessibilityService.SoftKeyboardController.ENABLE_IME_SUCCESS)) return false;
            return boards.switchToInputMethod(name);
        } catch (RuntimeException refused) {
            return false;
        }
    }

    /** Comes up over any app or game, even one that never asks for text. */
    static void summon(Context context) {
        if (!choose(context)) {
            try {
                if (state(context) == 1) context.getSystemService(InputMethodManager.class).showInputMethodPicker();
                else context.startActivity(new android.content.Intent(android.provider.Settings.ACTION_INPUT_METHOD_SETTINGS)
                        .addFlags(android.content.Intent.FLAG_ACTIVITY_NEW_TASK));
            } catch (RuntimeException missing) {
                // Nothing opens, and the game goes on.
            }
            return;
        }
        // The app has to have the buttons back first, and a new keyboard takes a moment to start.
        Handler main = new Handler(Looper.getMainLooper());
        main.postDelayed(new Runnable() {
            private int tries;

            @Override public void run() {
                if (running != null) running.requestShowSelf(0);
                if ((running == null || running.keys == null) && ++tries < 8) main.postDelayed(this, 250);
            }
        }, 250);
    }

    // Where it stands ---------------------------------------------------------------------------

    private SharedPreferences places() {
        return getSharedPreferences("keyboard", MODE_PRIVATE);
    }

    private Display lower() {
        Display own = getWindow().getWindow().getWindowManager().getDefaultDisplay();
        if (Displays.isLower(this, own)) return null;
        for (Display display : Displays.own(this)) if (Displays.isLower(this, display)) return display;
        return null;
    }

    @Override public boolean canMove() {
        return AynKeys.service() != null && lower() != null;
    }

    /** Some apps don't tell their name. */
    private String app() {
        return field.packageName == null ? "" : field.packageName;
    }

    private boolean placeBelow() {
        AccessibilityService service = AynKeys.service();
        Display display = lower();
        if (service == null || display == null || places().getBoolean(app(), false)) return false;
        Context on = service.createDisplayContext(display);
        Keys view = new Keys(on, this, true);
        // Left to itself, Android measures this with the width of the main screen.
        android.graphics.Point size = new android.graphics.Point();
        display.getRealSize(size);
        WindowManager.LayoutParams form = new WindowManager.LayoutParams(size.x, size.y, WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,
                WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE | WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN
                        | WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS | WindowManager.LayoutParams.FLAG_HARDWARE_ACCELERATED,
                PixelFormat.TRANSLUCENT);
        form.gravity = Gravity.BOTTOM;
        form.setTitle("Cartigan keyboard");
        try {
            on.getSystemService(WindowManager.class).addView(view, form);
        } catch (RuntimeException refused) {
            return false;
        }
        below = keys = view;
        return true;
    }

    private void clearBelow() {
        if (below == null) return;
        try {
            below.getContext().getSystemService(WindowManager.class).removeViewImmediate(below);
        } catch (RuntimeException gone) {
            // It went with its screen or with the service.
        }
        below = null;
    }

    private void place() {
        clearBelow();
        rest();
        if (placeBelow()) {
            // Android still wants a view here. This one is empty.
            setInputView(new View(this) {
                @Override protected void onMeasure(int width, int height) {
                    setMeasuredDimension(MeasureSpec.getSize(width), 1);
                }
            });
        } else {
            keys = new Keys(this, this, false);
            setInputView(keys);
        }
        keys.begin(field);
        ask();
    }

    @Override public View onCreateInputView() {
        return new View(this);
    }

    /** Never a page of its own over the game or app. */
    @Override public boolean onEvaluateFullscreenMode() {
        return false;
    }

    @Override public void onStartInputView(EditorInfo info, boolean restarting) {
        super.onStartInputView(info, restarting);
        // Some apps start the same field again after every letter.
        boolean same = restarting && keys != null && info.fieldId == field.fieldId && info.inputType == field.inputType
                && java.util.Objects.equals(info.packageName, field.packageName) && (below == null || below.isAttachedToWindow());
        field = info;
        start = info.initialSelStart;
        end = info.initialSelEnd;
        if (same) keys.refresh();
        else {
            slow = 0;
            place();
        }
        capital();
    }

    @Override public void onFinishInputView(boolean finishing) {
        super.onFinishInputView(finishing);
        leave();
    }

    @Override public void onWindowHidden() {
        super.onWindowHidden();
        leave();
    }

    @Override public void onDestroy() {
        leave();
        running = null;
        if (haptics != null) haptics.close();
        Displays.manager(this).unregisterDisplayListener(this);
        super.onDestroy();
    }

    private void leave() {
        rest();
        main.removeCallbacks(asking);
        if (keys != null) {
            keys.release();
            // Android may keep the view.
            keys.text(null, null);
            keys.words(new String[0]);
        }
        part = "";
        clearBelow();
        keys = null;
    }

    private void rest() {
        wayX = wayY = 0;
        pulledLeft = pulledRight = false;
        main.removeCallbacks(again);
    }

    // Text --------------------------------------------------------------------------------------

    private boolean plain() {
        return (field.inputType & InputType.TYPE_MASK_CLASS) == InputType.TYPE_NULL;
    }

    @Override public void type(String text) {
        InputConnection to = getCurrentInputConnection();
        if (to == null) return;
        // Emulators and terminals take keys and no text.
        KeyEvent[] events = plain() ? KeyCharacterMap.load(KeyCharacterMap.VIRTUAL_KEYBOARD).getEvents(text.toCharArray()) : null;
        if (events != null) for (KeyEvent event : events) to.sendKeyEvent(event);
        else to.commitText(text, 1);
        // Until the app has answered. Two quick letters aren't both large.
        if (keys != null && (field.inputType & InputType.TYPE_TEXT_FLAG_CAP_CHARACTERS) == 0) keys.capital(false);
        capital();
    }

    @Override public void erase() {
        InputConnection to = getCurrentInputConnection();
        if (to == null) return;
        // An app that doesn't tell where its cursor is gets the key. None of this waits for the app.
        if (plain() || start < 0) sendDownUpKeyEvents(KeyEvent.KEYCODE_DEL);
        else if (start != end) to.commitText("", 1);
        else to.deleteSurroundingTextInCodePoints(1, 0);
        capital();
    }

    @Override public void cursor(int way) {
        InputConnection to = getCurrentInputConnection();
        if (to == null) return;
        CharSequence there = plain() || start != end ? null : way < 0 ? to.getTextBeforeCursor(1, 0) : to.getTextAfterCursor(1, 0);
        // At its end, the same key would leave the field.
        if (there != null && there.length() == 0) return;
        sendDownUpKeyEvents(way < 0 ? KeyEvent.KEYCODE_DPAD_LEFT : KeyEvent.KEYCODE_DPAD_RIGHT);
    }

    @Override public void accent() {
        InputConnection to = getCurrentInputConnection();
        CharSequence before = to == null || plain() || start != end ? null : to.getTextBeforeCursor(1, 0);
        if (before == null || before.length() == 0) return;
        String next = Keys.accentAfter(before.charAt(0));
        if (next == null) return;
        to.beginBatchEdit();
        to.deleteSurroundingText(1, 0);
        to.commitText(next, 1);
        to.endBatchEdit();
    }

    @Override public void done() {
        if (action() != EditorInfo.IME_ACTION_NONE && sendDefaultEditorAction(true)) return;
        InputConnection to = getCurrentInputConnection();
        boolean lines = (field.inputType & InputType.TYPE_MASK_CLASS) == InputType.TYPE_CLASS_TEXT
                && (field.inputType & InputType.TYPE_TEXT_FLAG_MULTI_LINE) != 0;
        if (to != null && lines) to.commitText("\n", 1);
        else sendDownUpKeyEvents(KeyEvent.KEYCODE_ENTER);
        capital();
    }

    private int action() {
        if ((field.imeOptions & EditorInfo.IME_FLAG_NO_ENTER_ACTION) != 0) return EditorInfo.IME_ACTION_NONE;
        int action = field.imeOptions & EditorInfo.IME_MASK_ACTION;
        return action == EditorInfo.IME_ACTION_UNSPECIFIED ? EditorInfo.IME_ACTION_NONE : action;
    }

    @Override public String doneName() {
        return switch (action()) {
            case EditorInfo.IME_ACTION_GO -> "Go";
            case EditorInfo.IME_ACTION_SEARCH -> "Search";
            case EditorInfo.IME_ACTION_SEND -> "Send";
            case EditorInfo.IME_ACTION_NEXT -> "Next";
            case EditorInfo.IME_ACTION_DONE -> "Done";
            default -> "Enter";
        };
    }

    /** Asks soon, and once for many letters. */
    private void capital() {
        main.removeCallbacks(asking);
        main.postDelayed(asking, 60);
    }

    /** Asks the app whether a sentence begins here. */
    private void ask() {
        InputConnection to = getCurrentInputConnection();
        if (keys == null) return;
        if (to == null || plain()) {
            keys.capital(false);
            keys.text(null, null);
            suggest(null, null);
            return;
        }
        keys.capital(to.getCursorCapsMode(field.inputType) != 0);
        if (slow > 1) return;
        // Only to be shown while it is written. An app that takes long twice is left alone after that.
        long from = android.os.SystemClock.uptimeMillis();
        CharSequence before = to.getTextBeforeCursor(120, 0), after = before == null ? null : to.getTextAfterCursor(60, 0);
        CharSequence chosen = after == null ? null : to.getSelectedText(0);
        if (chosen != null) before = before + chosen.toString();
        slow = android.os.SystemClock.uptimeMillis() - from > 300 ? slow + 1 : 0;
        if (slow > 1) before = after = null;
        keys.text(before, after);
        suggest(chosen == null || chosen.length() == 0 ? before : null, after);
    }

    /** Only here in memory, and the words come from a list in the app. */
    private void suggest(CharSequence before, CharSequence after) {
        String[] lines = {""};
        if (before != null && start == end && !goesOn(after) && Keys.helps(field)) {
            try {
                String found = Native.words(before.toString());
                if (found != null) lines = found.split("\n", -1);
            } catch (LinkageError missing) {
                // The keyboard works without them.
            }
        }
        part = lines[0];
        keys.words(java.util.Arrays.copyOfRange(lines, 1, lines.length));
    }

    /** Whether the cursor is inside a word. */
    private static boolean goesOn(CharSequence after) {
        if (after == null || after.length() == 0) return false;
        char next = after.charAt(0);
        return Character.isLetterOrDigit(next) || next == '\'' || next == '\u2019';
    }

    @Override public void take(String word) {
        InputConnection to = getCurrentInputConnection();
        if (to == null || part.isEmpty()) return;
        // A letter may have come in since then.
        CharSequence before = to.getTextBeforeCursor(part.length() + 1, 0), after = to.getTextAfterCursor(1, 0);
        String own = before == null ? "" : before.toString();
        boolean longer = own.length() > part.length() && Character.isLetterOrDigit(own.charAt(0));
        if (own.endsWith(part) && !longer && start == end && !goesOn(after)) {
            to.beginBatchEdit();
            to.deleteSurroundingText(part.length(), 0);
            to.commitText(after != null && after.length() > 0 && after.charAt(0) == ' ' ? word : word + " ", 1);
            to.endBatchEdit();
        }
        part = "";
        capital();
    }

    @Override public String hint() {
        if (field.hintText != null && field.hintText.length() > 0) return field.hintText.toString();
        if (field.label != null && field.label.length() > 0) return field.label.toString();
        try {
            android.content.pm.PackageManager apps = getPackageManager();
            return apps.getApplicationLabel(apps.getApplicationInfo(field.packageName, 0)).toString();
        } catch (android.content.pm.PackageManager.NameNotFoundException | RuntimeException unknown) {
            return "Your text";
        }
    }

    @Override public void onUpdateSelection(int oldStart, int oldEnd, int newStart, int newEnd, int from, int to) {
        super.onUpdateSelection(oldStart, oldEnd, newStart, newEnd, from, to);
        start = newStart;
        end = newEnd;
        capital();
    }

    // Its own buttons ---------------------------------------------------------------------------

    @Override public void hide() {
        requestHideSelf(0);
    }

    @Override public void change() {
        getSystemService(InputMethodManager.class).showInputMethodPicker();
    }

    @Override public void moveAway() {
        // Kept for this app only, and only while it differs.
        SharedPreferences.Editor places = places().edit();
        if (below != null) places.putBoolean(app(), true);
        else places.remove(app());
        places.apply();
        place();
    }

    // Controller --------------------------------------------------------------------------------

    private static boolean pad(KeyEvent event) {
        int source = event.getSource();
        return KeyEvent.isGamepadButton(event.getKeyCode()) || (source & InputDevice.SOURCE_GAMEPAD) == InputDevice.SOURCE_GAMEPAD
                || (source & InputDevice.SOURCE_JOYSTICK) == InputDevice.SOURCE_JOYSTICK;
    }

    /** Whether a button does something on the keyboard. */
    private boolean press(int code, boolean first) {
        switch (code) {
            case KeyEvent.KEYCODE_DPAD_LEFT -> keys.move(-1, 0);
            case KeyEvent.KEYCODE_DPAD_RIGHT -> keys.move(1, 0);
            case KeyEvent.KEYCODE_DPAD_UP -> keys.move(0, -1);
            case KeyEvent.KEYCODE_DPAD_DOWN -> keys.move(0, 1);
            case KeyEvent.KEYCODE_BUTTON_X -> keys.strike(Keys.ERASE);
            case KeyEvent.KEYCODE_BUTTON_L1 -> keys.strike(Keys.LEFT);
            case KeyEvent.KEYCODE_BUTTON_R1 -> keys.strike(Keys.RIGHT);
            case KeyEvent.KEYCODE_BUTTON_A, KeyEvent.KEYCODE_DPAD_CENTER -> { if (first) keys.press(); }
            case KeyEvent.KEYCODE_BUTTON_Y -> { if (first) keys.strike(' '); }
            case KeyEvent.KEYCODE_BUTTON_L2 -> {
                if (first && !pulledLeft) keys.strike(Keys.SIGNS);
                pulledLeft = true;
            }
            case KeyEvent.KEYCODE_BUTTON_R2 -> {
                if (first && !pulledRight) keys.strike(Keys.SHIFT);
                pulledRight = true;
            }
            case KeyEvent.KEYCODE_BUTTON_THUMBL -> { if (first) keys.take(0); }
            case KeyEvent.KEYCODE_BUTTON_THUMBR -> { if (first) accent(); }
            case KeyEvent.KEYCODE_BUTTON_START -> { if (first) keys.strike(Keys.DONE); }
            // On the way up, so the app doesn't get half of it.
            case KeyEvent.KEYCODE_BUTTON_B -> { }
            default -> { return false; }
        }
        return true;
    }

    @Override public boolean onKeyDown(int code, KeyEvent event) {
        boolean first = event.getRepeatCount() == 0;
        // Also while it already goes away, or the app would get the rest of a long press.
        if (!first && down.contains(code) && keys == null) return true;
        if (keys == null || !isInputViewShown() || !pad(event) || !first && !down.contains(code)) return super.onKeyDown(code, event);
        if (!press(code, first)) return super.onKeyDown(code, event);
        down.add(code);
        return true;
    }

    @Override public boolean onKeyUp(int code, KeyEvent event) {
        if (!down.remove(code)) return super.onKeyUp(code, event);
        if (code == KeyEvent.KEYCODE_BUTTON_L2) pulledLeft = false;
        if (code == KeyEvent.KEYCODE_BUTTON_R2) pulledRight = false;
        if (code == KeyEvent.KEYCODE_BUTTON_B && keys != null) hide();
        return true;
    }

    @Override public boolean onGenericMotionEvent(MotionEvent event) {
        if (keys == null || !isInputViewShown() || !event.isFromSource(InputDevice.SOURCE_JOYSTICK)) return super.onGenericMotionEvent(event);
        int x = axis(event, MotionEvent.AXIS_HAT_X, MotionEvent.AXIS_X), y = axis(event, MotionEvent.AXIS_HAT_Y, MotionEvent.AXIS_Y);
        // One way at a time, so a slanted stick doesn't jump about.
        if (x != 0) y = 0;
        if (x != wayX || y != wayY) {
            wayX = x;
            wayY = y;
            main.removeCallbacks(again);
            if (x != 0 || y != 0) {
                keys.move(x, y);
                main.postDelayed(again, SLOW);
            }
        }
        float left = Math.max(event.getAxisValue(MotionEvent.AXIS_LTRIGGER), event.getAxisValue(MotionEvent.AXIS_BRAKE));
        float right = Math.max(event.getAxisValue(MotionEvent.AXIS_RTRIGGER), event.getAxisValue(MotionEvent.AXIS_GAS));
        if (left > 0.5f && !pulledLeft) keys.strike(Keys.SIGNS);
        if (right > 0.5f && !pulledRight) keys.strike(Keys.SHIFT);
        // It is up when both ways of telling say so.
        pulledLeft = left > (pulledLeft ? 0.3f : 0.5f) || down.contains(KeyEvent.KEYCODE_BUTTON_L2);
        pulledRight = right > (pulledRight ? 0.3f : 0.5f) || down.contains(KeyEvent.KEYCODE_BUTTON_R2);
        return true;
    }

    private static int axis(MotionEvent event, int hat, int stick) {
        float value = event.getAxisValue(hat);
        if (Math.abs(value) < 0.5f) value = event.getAxisValue(stick);
        return Math.abs(value) < 0.6f ? 0 : (int) Math.signum(value);
    }
}

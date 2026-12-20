package dev.thor.home;

import android.app.Presentation;
import android.content.SharedPreferences;
import android.hardware.display.DeviceProductInfo;
import android.hardware.display.DisplayManager;
import android.inputmethodservice.InputMethodService;
import android.os.Build;
import android.os.Process;
import android.view.Display;
import android.view.KeyEvent;
import android.view.View;
import android.view.Window;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputBinding;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;
import android.widget.FrameLayout;
import java.lang.ref.WeakReference;
import java.util.Locale;

import static android.text.InputType.*;
import static android.view.inputmethod.EditorInfo.*;

/** A direct, non-predictive input method. No text buffer, suggestions or surrounding-text queries. */
public final class CartiganIme extends InputMethodService implements DisplayManager.DisplayListener {
    private FrameLayout root;
    private KeyDeck deck;
    private Presentation lower;
    private int generation;
    private boolean inputViewActive;

    // Android may put the IME on display 0 for an editor on another display.
    // Only our own native search field can prove its actual location and focus.
    private static WeakReference<View> search = new WeakReference<>(null);
    static void registerSearch(View view) {
        if (view.getId() == View.NO_ID) view.setId(View.generateViewId());
        search = new WeakReference<>(view);
    }

    @Override public boolean onEvaluateFullscreenMode() { return false; }

    // A game controller can report a hardware keyboard. Honor incoming show
    // requests for real editors without changing the system's keyboard policy.
    private boolean hasEditor() {
        EditorInfo info = getCurrentInputEditorInfo();
        return getCurrentInputStarted() && info != null && info.inputType != TYPE_NULL;
    }

    private boolean editorReady() {
        return hasEditor() && getCurrentInputConnection() != null;
    }

    private boolean keepEditorVisible() {
        // A controller change can trigger a visibility check while Android
        // replaces the connection. Preserve a live view but never revive one.
        return hasEditor() && (inputViewActive || getCurrentInputConnection() != null);
    }

    @Override public boolean onEvaluateInputViewShown() {
        return super.onEvaluateInputViewShown() || keepEditorVisible();
    }

    @Override public boolean onShowInputRequested(int flags, boolean configChange) {
        return super.onShowInputRequested(flags, configChange) || keepEditorVisible();
    }

    // A reattached IME window may already have an editor with no new start callback.
    @Override public void onWindowShown() {
        super.onWindowShown();
        if (getWindow() != null) DisplayPace.prefer(getWindow().getWindow());
        inputViewActive = true;
        if (root == null || deck != null) return;
        if (isInputViewShown() && editorReady()) attachKeys(getCurrentInputEditorInfo());
        else restoreWhenReady(false);
    }

    @Override public View onCreateInputView() {
        detachKeys();
        getWindow().getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
        root = new FrameLayout(this);
        ImeInsets.install(root);
        root.setMinimumHeight(1); // Keep the system IME attached when its keys are on the lower screen.
        if (inputViewActive) restoreWhenReady(false);
        return root;
    }

    @Override public void onStartInput(EditorInfo info, boolean restarting) {
        // A connection replacement can be reported as a new input even while
        // the existing keyboard is visible. Only a finish/hide ends that view.
        boolean localRestart = restarting && inputViewActive && deck != null &&
                lower == null && isInputViewShown();
        detachKeys();
        super.onStartInput(info, restarting);
        if (localRestart && hasEditor() && getCurrentInputConnection() == null) {
            // Keep the local layout through the handoff instead of shrinking
            // to one pixel. The fresh deck cannot send until active() succeeds.
            attachKeys(getCurrentInputEditorInfo());
        } else if (inputViewActive) {
            restoreWhenReady(false);
        }
    }

    // The first layout can precede both the new InputConnection and the
    // window becoming visible. Never request a show or revive a hidden view.
    private void restoreWhenReady(boolean localOnly) {
        if (root == null) return;
        int epoch = generation;
        root.post(new Runnable() {
            int delay = 32;
            @Override public void run() {
                if (generation != epoch || !inputViewActive || deck != null) return;
                if (isInputViewShown() && editorReady()) {
                    if (localOnly) showLocal(getSharedPreferences("cartigan_keyboard", MODE_PRIVATE));
                    else attachKeys(getCurrentInputEditorInfo());
                } else if (delay <= 512) {
                    root.postDelayed(this, delay);
                    delay *= 2;
                } else if (isInputViewShown() && hasEditor()) {
                    // Some apps reconnect without a new start callback. Leave
                    // local keys in place, inert until active() sees a connection.
                    showLocal(getSharedPreferences("cartigan_keyboard", MODE_PRIVATE));
                }
            }
        });
    }

    @Override public void onStartInputView(EditorInfo info, boolean restarting) {
        super.onStartInputView(info, restarting);
        detachKeys();
        inputViewActive = true;
        attachKeys(info);
    }

    private void attachKeys(EditorInfo info) {
        if (root == null || info == null) return;
        SharedPreferences prefs = getSharedPreferences("cartigan_keyboard", MODE_PRIVATE);
        if (prefs.getBoolean("lower", true)) {
            Display display = trustedLower(info);
            if (display != null && showLower(display, prefs)) return;
        }
        showLocal(prefs);
        // Android may attach the display and the connection in either order.
        // Keep the local keys usable while waiting for both, with no forced show.
        if (!prefs.getBoolean("lower", true) || (info.inputType & TYPE_MASK_CLASS) != TYPE_CLASS_TEXT ||
                placementReady()) return;
        int epoch = generation;
        root.post(new Runnable() {
            int delay = 32;
            @Override public void run() {
                if (epoch != generation || !inputViewActive || deck == null || lower != null ||
                        !prefs.getBoolean("lower", true)) return;
                if (!placementReady()) {
                    if (delay <= 512) {
                        root.postDelayed(this, delay);
                        delay *= 2;
                    }
                    return;
                }
                Display destination = trustedLower(getCurrentInputEditorInfo());
                if (destination == null) return;
                detachKeys();
                if (!showLower(destination, prefs)) showLocal(prefs);
            }
        });
    }

    private boolean placementReady() {
        return active() && getWindow().getWindow().getDecorView().getDisplay() != null;
    }

    private KeyDeck keys(android.content.Context context, SharedPreferences prefs) {
        int token = generation;
        KeyDeck keys = new KeyDeck(context, prefs.getInt("accent", 0xff007e71),
            prefs.getBoolean("dark", false), prefs.getInt("keycaps", 0), key -> send(token, key));
        EditorInfo info = getCurrentInputEditorInfo();
        keys.reset(numberMarks(info == null ? TYPE_NULL : info.inputType));
        if (info != null) keys.editor(command(info),
                navigation(info, IME_ACTION_PREVIOUS), navigation(info, IME_ACTION_NEXT));
        return keys;
    }

    // Null selects the text layout. An empty string is the digit-only pad.
    // The editor decides which decimal separator it accepts.
    private static String numberMarks(int inputType) {
        switch (inputType & TYPE_MASK_CLASS) {
            case TYPE_CLASS_PHONE: return "+*#,";
            case TYPE_CLASS_DATETIME: return "/-:.";
            case TYPE_CLASS_NUMBER:
                if ((inputType & TYPE_MASK_VARIATION) == TYPE_NUMBER_VARIATION_PASSWORD) return "";
                boolean signed = (inputType & TYPE_NUMBER_FLAG_SIGNED) != 0;
                boolean decimal = (inputType & TYPE_NUMBER_FLAG_DECIMAL) != 0;
                return (signed ? "-+" : "") + (decimal ? ".," : "");
            default: return null;
        }
    }

    private void showLocal(SharedPreferences prefs) {
        deck = keys(this, prefs);
        root.addView(deck, -1, -2);
    }

    private static boolean matches(Display display, int width, int height) {
        if (display == null || !display.isValid() || display.getState() != Display.STATE_ON ||
                (display.getFlags() & (Display.FLAG_PRIVATE | Display.FLAG_SECURE)) != Display.FLAG_SECURE)
            return false;
        Display.Mode mode = display.getMode();
        int w = mode.getPhysicalWidth(), h = mode.getPhysicalHeight();
        return Math.max(w, h) == width && Math.min(w, h) == height;
    }

    // Product information can be absent on either panel. Known Thor layouts
    // use 0/4 or 0/1. Allow other IDs only when Android proves a built-in sink.
    private static boolean lowerPanel(Display display) {
        int id = display.getDisplayId();
        if (id <= Display.DEFAULT_DISPLAY || !matches(display, 1240, 1080)) return false;
        if (Build.VERSION.SDK_INT >= 31) {
            DeviceProductInfo product;
            try { product = display.getDeviceProductInfo(); }
            catch (RuntimeException gone) { return false; }
            if (product != null) {
                int type = product.getConnectionToSinkType();
                if (type != DeviceProductInfo.CONNECTION_TO_SINK_UNKNOWN)
                    return type == DeviceProductInfo.CONNECTION_TO_SINK_BUILT_IN;
            }
        }
        return id == 1 || id == 4;
    }

    private Display trustedLower(EditorInfo info) {
        if (info == null || info.packageName == null || info.packageName.isEmpty() ||
                (info.inputType & TYPE_MASK_CLASS) != TYPE_CLASS_TEXT || !editorReady()) return null;
        InputBinding binding = getCurrentInputBinding();
        if (binding == null) return null;
        int variation = info.inputType & TYPE_MASK_VARIATION;
        Display upper;
        if (getPackageName().equals(info.packageName)) {
            View target = search.get();
            if (variation != 0 || binding.getUid() != Process.myUid() || target == null ||
                    target.getId() != info.fieldId || !target.hasFocus() || !target.hasWindowFocus() ||
                    !target.isAttachedToWindow() || !target.isShown()) return null;
            upper = target.getDisplay();
        } else {
            // The IME window is the only public display signal for another app.
            // Never move sensitive fields, private sessions or application-owned
            // special editors into a second window.
            if (binding.getUid() == Process.myUid() || (info.imeOptions & IME_FLAG_NO_PERSONALIZED_LEARNING) != 0 ||
                    (variation != 0 && variation != TYPE_TEXT_VARIATION_WEB_EDIT_TEXT &&
                     variation != TYPE_TEXT_VARIATION_SHORT_MESSAGE &&
                     variation != TYPE_TEXT_VARIATION_LONG_MESSAGE &&
                     variation != TYPE_TEXT_VARIATION_FILTER)) return null;
            upper = getWindow().getWindow().getDecorView().getDisplay();
            if (upper == null) return null;
        }

        return trustedLowerPanel(this, upper);
    }

    // Both the system keyboard and our browser require the physical panel.
    // Never forward input to a cast display, HDMI or an ambiguous pair.
    static Display trustedLowerPanel(android.content.Context context, Display upper) {
        try { return inspectPanels(context, upper); }
        catch (RuntimeException disconnected) { return null; }
    }

    private static Display inspectPanels(android.content.Context context, Display upper) {
        String maker = (Build.MANUFACTURER + " " + Build.BRAND).toLowerCase(Locale.ROOT);
        String product = (Build.MODEL + " " + Build.DEVICE + " " + Build.PRODUCT).toLowerCase(Locale.ROOT);
        if (!java.util.Arrays.asList(maker.split("[^a-z0-9]+")).contains("ayn") ||
                !(product.contains("odin2thor") ||
                  java.util.Arrays.asList(product.split("[^a-z0-9]+")).contains("thor"))) return null;
        if (!matches(upper, 1920, 1080) || upper.getDisplayId() != Display.DEFAULT_DISPLAY) return null;
        DisplayManager manager = context.getSystemService(DisplayManager.class);
        if (manager == null) return null;
        Display[] displays = manager.getDisplays();
        if (displays.length != 2) return null;
        Display first = displays[0], second = displays[1];
        if (first.getDisplayId() != Display.DEFAULT_DISPLAY) {
            first = displays[1];
            second = displays[0];
        }
        if (first.getDisplayId() != Display.DEFAULT_DISPLAY || !matches(first, 1920, 1080)) return null;
        return lowerPanel(second) ? second : null;
    }

    private boolean showLower(Display display, SharedPreferences prefs) {
        try {
            Presentation panel = new Presentation(this, display);
            lower = panel;
            Window window = panel.getWindow();
            DisplayPace.prefer(window);
            window.addFlags(WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE | WindowManager.LayoutParams.FLAG_SECURE);
            panel.setCancelable(false);
            deck = keys(panel.getContext(), prefs);
            panel.setContentView(deck);
            panel.setOnDismissListener(dialog -> { if (lower == panel) fallback(); });
            panel.show();
            // A rejected or hidden presentation must not strand the user
            // with a one-pixel input surface and no usable keys.
            root.postDelayed(() -> {
                if (lower == panel && (!panel.isShowing() || deck == null ||
                        !deck.isShown() || deck.getWidth() == 0 || deck.getHeight() == 0 ||
                        trustedLower(getCurrentInputEditorInfo()) == null)) fallback();
            }, 420);
            getSystemService(DisplayManager.class).registerDisplayListener(this, null);
            return true;
        } catch (RuntimeException unavailable) {
            // A valid display can disappear or reject the presentation during construction.
            detachKeys();
            return false;
        }
    }

    private void fallback() {
        detachKeys();
        // A lower display can disappear while the IME window is still
        // attaching. Keep local keys ready for its first visible frame.
        if (!inputViewActive || root == null) return;
        if (editorReady()) {
            showLocal(getSharedPreferences("cartigan_keyboard", MODE_PRIVATE));
        } else {
            // Wait for a replacement editor without reopening the failed presentation.
            restoreWhenReady(true);
        }
    }

    @Override public void onDisplayAdded(int id) { if (lower != null) fallback(); }
    @Override public void onDisplayRemoved(int id) { if (lower != null) fallback(); }
    @Override public void onDisplayChanged(int id) {
        if (lower != null && trustedLower(getCurrentInputEditorInfo()) == null) fallback();
    }

    private boolean active() {
        return inputViewActive && deck != null && isInputViewShown() && editorReady();
    }

    @Override public boolean onKeyDown(int code, KeyEvent event) {
        return (active() && deck.handle(event)) || super.onKeyDown(code, event);
    }
    @Override public boolean onKeyUp(int code, KeyEvent event) {
        return (active() && deck.handle(event)) || super.onKeyUp(code, event);
    }

    private void send(int token, String key) {
        if (token != generation || !active() || key == null || key.isEmpty()) return;
        if ("@hide".equals(key)) { requestHideSelf(0); return; }
        if ("@switch".equals(key)) {
            getSystemService(InputMethodManager.class).showInputMethodPicker();
            return;
        }
        EditorInfo info = getCurrentInputEditorInfo();
        if (lower != null && trustedLower(info) == null) { fallback(); return; }
        InputConnection connection = getCurrentInputConnection();
        if (connection == null || info == null) return;
        switch (key) {
            case "@delete": sendDownUpKeyEvents(KeyEvent.KEYCODE_DEL); break;
            case "@left": sendDownUpKeyEvents(KeyEvent.KEYCODE_DPAD_LEFT); break;
            case "@right": sendDownUpKeyEvents(KeyEvent.KEYCODE_DPAD_RIGHT); break;
            case "@previous":
            case "@next":
                int direction = "@previous".equals(key) ? IME_ACTION_PREVIOUS : IME_ACTION_NEXT;
                if (navigation(info, direction)) connection.performEditorAction(direction);
                break;
            case "@enter": enter(connection, info); break;
            default:
                if (key.codePointCount(0, key.length()) == 1) connection.commitText(key, 1);
        }
    }

    private static boolean multiline(EditorInfo info) {
        return (info.inputType & TYPE_MASK_CLASS) == TYPE_CLASS_TEXT &&
                (info.inputType & TYPE_TEXT_FLAG_MULTI_LINE) != 0;
    }

    private static boolean custom(EditorInfo info) {
        return info.actionLabel != null && info.actionLabel.length() > 0;
    }

    // Never copy app-provided labels or field contents to the second display.
    private static String command(EditorInfo info) {
        if ((info.imeOptions & IME_FLAG_NO_ENTER_ACTION) == 0) {
            if (custom(info)) return "Action";
            switch (info.imeOptions & IME_MASK_ACTION) {
                case IME_ACTION_GO: return "Go";
                case IME_ACTION_SEARCH: return "Search";
                case IME_ACTION_SEND: return "Send";
                case IME_ACTION_NEXT: return "Next";
                case IME_ACTION_PREVIOUS: return "Previous";
                case IME_ACTION_DONE: return "Done";
            }
        }
        return multiline(info) ? "New line" : "Enter";
    }

    private static boolean navigation(EditorInfo info, int direction) {
        if (info.inputType == TYPE_NULL) return false;
        int flag = direction == IME_ACTION_PREVIOUS ? IME_FLAG_NAVIGATE_PREVIOUS : IME_FLAG_NAVIGATE_NEXT;
        return (info.imeOptions & flag) != 0 ||
                (!custom(info) && (info.imeOptions & IME_MASK_ACTION) == direction);
    }

    private void enter(InputConnection connection, EditorInfo info) {
        if ((info.imeOptions & IME_FLAG_NO_ENTER_ACTION) == 0) {
            int action = info.imeOptions & IME_MASK_ACTION;
            if (custom(info)) {
                connection.performEditorAction(info.actionId);
                return;
            }
            if (action >= IME_ACTION_GO && action <= IME_ACTION_PREVIOUS) {
                // A failed action means the connection is invalid. Never replay it as Enter.
                connection.performEditorAction(action);
                return;
            }
        }
        if (multiline(info)) connection.commitText("\n", 1);
        else sendDownUpKeyEvents(KeyEvent.KEYCODE_ENTER);
    }

    private void release() {
        inputViewActive = false;
        detachKeys();
    }

    private void detachKeys() {
        generation++;
        if (deck != null) {
            deck.reset(false);
            deck = null;
        }
        if (root != null) root.removeAllViews();
        if (lower != null) {
            Presentation old = lower;
            lower = null;
            // A display may disappear during presentation setup or teardown.
            // One failed cleanup must not prevent the keyboard falling back.
            try { getSystemService(DisplayManager.class).unregisterDisplayListener(this); }
            catch (RuntimeException unavailable) { /* Display service disconnected. */ }
            try { old.dismiss(); }
            catch (RuntimeException detached) { /* The window is already gone. */ }
        }
    }

    @Override public void onFinishInputView(boolean finishing) {
        release();
        super.onFinishInputView(finishing);
    }
    @Override public void onWindowHidden() {
        release();
        super.onWindowHidden();
    }
    @Override public void onFinishInput() {
        release();
        super.onFinishInput();
    }
    @Override public void onUnbindInput() {
        release();
        super.onUnbindInput();
    }
    @Override public void onDestroy() {
        release();
        root = null;
        super.onDestroy();
    }
}

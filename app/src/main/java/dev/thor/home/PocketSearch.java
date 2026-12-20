package dev.thor.home;

import android.os.Build;
import android.app.Activity;
import android.app.Dialog;
import android.os.Bundle;
import android.text.Editable;
import android.text.TextWatcher;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.View;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodManager;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.TextView;
import java.util.function.Consumer;
import java.util.function.ToIntFunction;

/** Local search sheet shared by the recovery library and isolated app drawer. */
final class PocketSearch extends Dialog {
    private final String hint, initial;
    private final ToIntFunction<String> count;
    private final Consumer<String> commit;
    private EditText field;
    private TextView total;
    private Button change;
    private KeyDeck keys;
    private boolean androidKeys, done;
    private int accent = PocketStyle.ACCENT, theme;
    private boolean dark;
    private Consumer<EditText> register;

    PocketSearch(Activity host, String hint, String initial, ToIntFunction<String> count, Consumer<String> commit) {
        super(host, android.R.style.Theme_Material_Light_NoActionBar_Fullscreen);
        setOwnerActivity(host);
        this.hint = hint;
        this.initial = initial;
        this.count = count;
        this.commit = commit;
    }

    void options(int accent, boolean dark, int theme, Consumer<EditText> register) {
        this.accent = accent;
        this.dark = dark;
        this.theme = theme;
        this.register = register;
    }

    private int dp(int n) { return Math.round(n * getContext().getResources().getDisplayMetrics().density); }

    private Button button(String label, Runnable action) {
        Button b = new Button(getContext(), null, 0);
        b.setBackground(PocketStyle.button(getContext()));
        b.setText(label);
        b.setTextColor(PocketStyle.INK);
        b.setGravity(Gravity.CENTER);
        b.setAutoSizeTextTypeUniformWithConfiguration(11, 16, 1, TypedValue.COMPLEX_UNIT_SP);
        b.setSingleLine();
        b.setOnClickListener(view -> action.run());
        return b;
    }

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        setTitle(hint);
        getWindow().setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_STATE_HIDDEN |
            WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE);
        LinearLayout body = new LinearLayout(getContext());
        body.setOrientation(LinearLayout.VERTICAL);
        body.setBackground(PocketStyle.background());
        body.setPadding(dp(8),dp(6),dp(8),dp(6));
        LinearLayout header = new LinearLayout(getContext());
        header.setGravity(Gravity.CENTER_VERTICAL);
        total = new TextView(getContext());
        total.setSingleLine();
        total.setGravity(Gravity.CENTER);
        total.setTextColor(PocketStyle.INK);
        total.setAutoSizeTextTypeUniformWithConfiguration(11, 17, 1, TypedValue.COMPLEX_UNIT_SP);
        total.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
        change = button("Android", () -> system(!androidKeys));
        header.addView(button("B  Cancel", this::cancel), new LinearLayout.LayoutParams(0,-1,1));
        header.addView(total, new LinearLayout.LayoutParams(0,-1,1.35f));
        header.addView(change, new LinearLayout.LayoutParams(0,-1,1));
        header.addView(button("Search", this::apply), new LinearLayout.LayoutParams(0,-1,1));
        body.addView(header,-1,dp(48));

        field = new EditText(getContext());
        field.setId(View.generateViewId());
        field.setSingleLine();
        field.setHint(hint);
        field.setTextColor(PocketStyle.INK);
        field.setHintTextColor(PocketStyle.MUTED);
        field.setSaveEnabled(false);
        field.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
        if (Build.VERSION.SDK_INT >= 30) field.setImportantForContentCapture(View.IMPORTANT_FOR_CONTENT_CAPTURE_NO);
        field.setShowSoftInputOnFocus(false);
        field.setImeOptions(EditorInfo.IME_ACTION_SEARCH | EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING);
        field.setText(initial);
        field.setSelection(field.length());
        field.setOnEditorActionListener((v,id,event) -> { apply(); return true; });
        field.addTextChangedListener(new TextWatcher() {
            public void beforeTextChanged(CharSequence s,int start,int length,int after) {}
            public void onTextChanged(CharSequence s,int start,int before,int n) {}
            public void afterTextChanged(Editable s) { recount(); }
        });
        LinearLayout query = new LinearLayout(getContext());
        query.addView(field,new LinearLayout.LayoutParams(0,-1,1));
        query.addView(button("Clear", () -> { field.setText(""); field.requestFocusFromTouch(); }),dp(70),-1);
        body.addView(query,-1,dp(48));
        keys = new KeyDeck(getContext(), accent, dark, theme, this::key);
        body.addView(keys,new LinearLayout.LayoutParams(-1,0,1));
        PocketInsets.protect(getWindow(), body);
        setContentView(body);
        field.requestFocusFromTouch();
        recount();
    }

    void recount() {
        if (field == null || done) return;
        int n = count.applyAsInt(field.getText().toString());
        total.setText(n < 0 ? "Loading…" : n == 1 ? "1 match" : n + " matches");
    }

    private void system(boolean use) {
        dismissButton = 0;
        androidKeys = use;
        keys.reset(false);
        keys.setVisibility(use ? View.GONE : View.VISIBLE);
        change.setText(use ? "Cartigan" : "Android");
        field.setShowSoftInputOnFocus(use);
        field.requestFocusFromTouch();
        InputMethodManager manager = getContext().getSystemService(InputMethodManager.class);
        if (!use) {
            if (manager != null) manager.hideSoftInputFromWindow(field.getWindowToken(),0);
            return;
        }
        if (register != null) register.accept(field);
        field.post(() -> {
            if (done || !isShowing() || !androidKeys) return;
            if (manager == null || !manager.showSoftInput(field,0)) system(false);
        });
    }

    private void key(String token) {
        if (done || androidKeys || !isShowing() || !field.hasWindowFocus()) return;
        switch (token) {
            case "@enter": apply(); break;
            case "@hide": cancel(); break;
            case "@switch": system(true); break;
            default:
                field.requestFocusFromTouch();
                edit(field, token);
        }
    }

    static void edit(EditText field, String key) {
        Editable text = field.getText();
        int a = field.getSelectionStart(), b = field.getSelectionEnd();
        int start = Math.max(0,Math.min(a,b)), end = Math.max(0,Math.max(a,b));
        if ("@left".equals(key)) {
            field.setSelection(start == end && start > 0 ? Character.offsetByCodePoints(text,start,-1) : start);
        } else if ("@right".equals(key)) {
            field.setSelection(start == end && end < text.length() ? Character.offsetByCodePoints(text,end,1) : end);
        } else if ("@delete".equals(key)) {
            if (start == end && start > 0) start = Character.offsetByCodePoints(text,start,-1);
            text.delete(start,end);
            field.setSelection(start);
        } else if (key.codePointCount(0,key.length()) == 1) {
            text.replace(start,end,key);
            field.setSelection(start + key.length());
        }
    }

    private void apply() {
        if (done || !isShowing()) return;
        done = true;
        String query = field.getText().toString().trim();
        dismiss();
        commit.accept(query);
    }

    // Search may open on X down. The matching up belongs to the drawer,
    // even if the user switched to the Android keyboard in the meantime.
    private int dismissButton, dismissDevice;
    private long dismissTime;
    @Override public boolean dispatchKeyEvent(KeyEvent event) {
        if (!done && keys != null) {
            if (!androidKeys && keys.handle(event)) return true;
            if (androidKeys && (event.getKeyCode()==KeyEvent.KEYCODE_BUTTON_X ||
                    event.getKeyCode()==KeyEvent.KEYCODE_BUTTON_B)) {
                if (event.getAction() == KeyEvent.ACTION_DOWN && event.getRepeatCount() == 0) {
                    dismissButton = event.isCanceled() || !field.hasWindowFocus() ? 0 : event.getKeyCode();
                    dismissDevice = event.getDeviceId();
                    dismissTime = event.getDownTime();
                } else if (event.getAction() == KeyEvent.ACTION_UP &&
                        event.getKeyCode() == dismissButton && event.getDeviceId() == dismissDevice &&
                        event.getDownTime() == dismissTime) {
                    dismissButton = 0;
                    if (!event.isCanceled() && field.hasWindowFocus()) system(false);
                }
                return true;
            }
        }
        return super.dispatchKeyEvent(event);
    }

    @Override public void onBackPressed() {
        if (androidKeys) system(false);
        else cancel();
    }

    @Override public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        if (!focused) {
            dismissButton = 0;
            if (keys != null) keys.reset(false);
        }
    }

    @Override protected void onStop() {
        done = true;
        if (keys != null) keys.reset(false);
        super.onStop();
    }
}

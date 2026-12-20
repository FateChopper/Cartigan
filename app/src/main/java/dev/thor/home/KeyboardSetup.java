package dev.thor.home;

import android.app.Activity;
import android.content.ComponentName;
import android.content.Intent;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.os.Build;
import android.provider.Settings;
import android.view.View;
import android.view.ViewTreeObserver;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodInfo;
import android.view.inputmethod.InputMethodManager;
import android.widget.EditText;
import java.util.function.BiConsumer;

/** The user makes all system keyboard choices in Android. Only Cartigan's own state leaves this class. */
final class KeyboardSetup {
    private final Activity host;
    private final BiConsumer<String,String> emit;
    private final SharedPreferences prefs;
    private ConsoleDialog test;
    private boolean visited;

    KeyboardSetup(Activity activity, BiConsumer<String,String> emit) {
        host = activity;
        this.emit = emit;
        prefs = host.getSharedPreferences("cartigan_keyboard", Activity.MODE_PRIVATE);
    }

    void style(String hex, boolean dark, int theme) {
        if (theme < 0 || theme > 3) theme = 0;
        int accent = hex != null && hex.matches("#[0-9a-fA-F]{6}") ? Color.parseColor(hex) : 0xff007e71;
        if (prefs.getInt("accent", 0xff007e71) == accent && prefs.getBoolean("dark", false) == dark
                && prefs.getInt("keycaps", 0) == theme) return;
        prefs.edit().putInt("accent", accent).putBoolean("dark", dark).putInt("keycaps", theme).apply();
    }

    String state() {
        InputMethodManager manager = host.getSystemService(InputMethodManager.class);
        ComponentName own = new ComponentName(host, CartiganIme.class);
        try {
            for (InputMethodInfo info : manager.getEnabledInputMethodList()) {
                if (!own.equals(info.getComponent())) continue;
                if (Build.VERSION.SDK_INT >= 34) {
                    InputMethodInfo selected = manager.getCurrentInputMethodInfo();
                    if (selected != null)
                        return own.equals(selected.getComponent()) ? "selected" : "enabled";
                }
                String id = Settings.Secure.getString(host.getContentResolver(), Settings.Secure.DEFAULT_INPUT_METHOD);
                return id != null && own.equals(ComponentName.unflattenFromString(id)) ? "selected" : "enabled";
            }
            for (InputMethodInfo info : manager.getInputMethodList())
                if (own.equals(info.getComponent())) return "off";
            return "missing";
        } catch (RuntimeException unavailable) {
            return "unknown";
        }
    }

    private void physicalKeyboard() {
        try {
            host.startActivity(new Intent(Settings.ACTION_HARD_KEYBOARD_SETTINGS));
        } catch (RuntimeException unavailable) {
            host.startActivity(new Intent(Settings.ACTION_INPUT_METHOD_SETTINGS));
        }
    }

    void refresh() {
        if (visited) emit.accept("keyboardState", state() + (prefs.getBoolean("lower", true) ? ":1" : ":0"));
    }

    void action(String command) {
        visited = true;
        try {
            switch (command) {
                case "status": refresh(); break;
                case "settings": host.startActivity(new Intent(Settings.ACTION_INPUT_METHOD_SETTINGS)); break;
                case "hardware": physicalKeyboard(); break;
                case "picker": host.getSystemService(InputMethodManager.class).showInputMethodPicker(); break;
                case "test": testField(); break;
                case "lower":
                    prefs.edit().putBoolean("lower", !prefs.getBoolean("lower", true)).apply();
                    refresh();
                    break;
            }
        } catch (RuntimeException unavailable) {
            close();
            emit.accept("status", "Open Keyboard settings in Android to choose an input method.");
        }
    }

    private void testField() {
        if (test != null) return;
        EditText field = new EditText(host);
        boolean dark = prefs.getBoolean("dark", false);
        field.setTextColor(dark ? Color.WHITE : 0xff173049);
        field.setHintTextColor(dark ? 0xffadc5d5 : 0xff486072);
        field.setHint("Type a few letters");
        field.setSingleLine();
        field.setShowSoftInputOnFocus(true);
        CartiganIme.registerSearch(field);
        field.setSaveEnabled(false);
        field.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
        if (Build.VERSION.SDK_INT >= 30) field.setImportantForContentCapture(View.IMPORTANT_FOR_CONTENT_CAPTURE_NO);
        field.setImeOptions(EditorInfo.IME_ACTION_DONE | EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING);
        ConsoleDialog dialog = new ConsoleDialog.Builder(host).setTitle("Android keyboard test")
            .setMessage("Try the selected keyboard. Use sample text only.")
            .setView(field).setNegativeButton("Close", null).create();
        test = dialog;
        dialog.setCanceledOnTouchOutside(false);
        dialog.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
        dialog.getWindow().setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_VISIBLE |
            WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE);
        field.setOnEditorActionListener((v, action, event) -> {
            if (action != EditorInfo.IME_ACTION_DONE) return false;
            dialog.dismiss();
            return true;
        });
        ViewTreeObserver.OnWindowFocusChangeListener firstFocus = new ViewTreeObserver.OnWindowFocusChangeListener() {
            private boolean requested;
            @Override public void onWindowFocusChanged(boolean focused) {
                if (!focused || requested) return;
                // The dialog can have a focused editor before Android gives
                // its window an input connection. Ask once after both settle.
                field.post(() -> {
                    if (requested || test != dialog || !dialog.isShowing() ||
                            !field.isAttachedToWindow() || !field.hasWindowFocus() || !field.hasFocus()) return;
                    requested = true;
                    field.getViewTreeObserver().removeOnWindowFocusChangeListener(this);
                    InputMethodManager manager = host.getSystemService(InputMethodManager.class);
                    if (manager != null) manager.showSoftInput(field, 0);
                });
            }
        };
        dialog.setOnDismissListener(d -> {
            field.getViewTreeObserver().removeOnWindowFocusChangeListener(firstFocus);
            field.setText("");
            if (test == dialog) test = null;
        });
        dialog.show();
        dialog.getWindow().clearFlags(WindowManager.LayoutParams.FLAG_ALT_FOCUSABLE_IM);
        field.requestFocusFromTouch();
        field.getViewTreeObserver().addOnWindowFocusChangeListener(firstFocus);
        firstFocus.onWindowFocusChanged(field.hasWindowFocus());
    }

    void close() {
        if (test != null) test.dismiss();
        test = null;
    }
}

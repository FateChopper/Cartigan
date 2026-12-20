package dev.thor.home;

import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Path;
import android.os.Bundle;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewConfiguration;
import android.view.accessibility.AccessibilityNodeInfo;
import android.widget.Button;
import android.widget.LinearLayout;

/** A lower-screen controller for Cartigan's own browser. No editing buffer or global input. */
final class BrowserDeck extends LinearLayout {
    interface Target {
        void move(float dx, float dy);
        void tap();
        void scroll(float dy);
        void key(String token);
        void location();
        void back();
    }

    private final Target target;
    private final Button mode;
    private final Pad pad;
    private KeyDeck keyboard;

    BrowserDeck(Context context, Target target) {
        super(context);
        this.target = target;
        setOrientation(VERTICAL);
        setMotionEventSplittingEnabled(false);
        setSaveFromParentEnabled(false);
        setBackground(PocketStyle.background());
        int gap = dp(8);
        setPadding(gap, gap, gap, gap);
        LinearLayout bar = new LinearLayout(context);
        addView(bar, -1, dp(48));
        control(bar, "Back", target::back);
        control(bar, "Address", target::location);
        mode = control(bar, "Keyboard", () -> {
            if (typing()) showPad();
            else showKeyboard();
        });
        pad = new Pad(context);
        addView(pad, body());
    }

    private int dp(int n) { return Math.round(n * getResources().getDisplayMetrics().density); }

    private LayoutParams body() {
        LayoutParams p = new LayoutParams(-1, 0, 1f);
        p.topMargin = dp(8);
        return p;
    }

    private Button control(LinearLayout bar, String label, Runnable action) {
        Button button = new Button(getContext(), null, 0);
        button.setText(label);
        button.setAllCaps(false);
        button.setTextColor(PocketStyle.INK);
        button.setTypeface(NativeType.round(getContext()));
        button.setBackground(PocketStyle.button(getContext()));
        button.setGravity(Gravity.CENTER);
        button.setSingleLine();
        button.setPadding(dp(6), 0, dp(6), 0);
        button.setAutoSizeTextTypeUniformWithConfiguration(10, 17, 1, TypedValue.COMPLEX_UNIT_SP);
        button.setOnClickListener(v -> { if (isAttachedToWindow() && isShown()) action.run(); });
        LayoutParams bounds = new LayoutParams(0, -1, 1f);
        if (bar.getChildCount() > 0) bounds.setMarginStart(dp(6));
        bar.addView(button, bounds);
        return button;
    }

    private boolean typing() { return keyboard != null && keyboard.getVisibility() == VISIBLE; }

    void showKeyboard() {
        if (typing()) return;
        pad.cancel();
        pad.setVisibility(GONE);
        if (keyboard == null) {
            SharedPreferences prefs = getContext().getSharedPreferences("cartigan_keyboard", Context.MODE_PRIVATE);
            keyboard = new KeyDeck(getContext(), prefs.getInt("accent", PocketStyle.ACCENT),
                prefs.getBoolean("dark", false), prefs.getInt("keycaps", 0), this::type);
            addView(keyboard, body());
        }
        keyboard.setVisibility(VISIBLE);
        mode.setText("Touchpad");
    }

    void showPad() {
        if (!typing()) return;
        keyboard.reset(false);
        keyboard.setVisibility(GONE);
        pad.setVisibility(VISIBLE);
        mode.setText("Keyboard");
    }

    private void type(String token) {
        if (!typing() || !isAttachedToWindow() || !isShown()) return;
        if ("@hide".equals(token) || "@switch".equals(token)) showPad();
        else target.key(token);
    }

    boolean handleKey(KeyEvent event) {
        return typing() && keyboard.handle(event);
    }

    private final class Pad extends View {
        private final BrowserPadMotion motion;
        private final Paint ink = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Path pointer = new Path();
        private float edge, unit;

        Pad(Context context) {
            super(context);
            motion = new BrowserPadMotion(target, ViewConfiguration.get(context).getScaledTouchSlop());
            ink.setTypeface(NativeType.round(context));
            ink.setTextAlign(Paint.Align.CENTER);
            ink.setStrokeCap(Paint.Cap.ROUND);
            setBackground(PocketStyle.tile(context));
            setClickable(true);
            setFocusable(true);
            setContentDescription("Touchpad. Drag to move the pointer. Tap to click. Scroll with two fingers or the right edge.");
        }

        @Override protected void onSizeChanged(int w, int h, int oldW, int oldH) {
            super.onSizeChanged(w, h, oldW, oldH);
            cancel();
            edge = w - Math.min(w * .25f, Math.max(dp(48), w * .15f));
            unit = Math.min(edge / 310f, h / 205f);
            pointer.rewind();
            pointer.moveTo(-17, -22);
            pointer.lineTo(21, 5);
            pointer.lineTo(5, 8);
            pointer.lineTo(-5, 21);
            pointer.close();
        }

        @Override protected void onDraw(Canvas c) {
            super.onDraw(c);
            float x = edge * .5f, y = getHeight() * .5f;
            float rail = (edge + getWidth()) * .5f;
            ink.setColor(0xffd4efed);
            float inset = 8 * unit;
            c.drawRoundRect(edge, inset, getWidth() - inset, getHeight() - inset,
                15 * unit, 15 * unit, ink);
            ink.setColor(PocketStyle.ACCENT);
            ink.setStrokeWidth(3 * unit);
            rail -= inset * .5f;
            for (int direction = -1; direction <= 1; direction += 2) {
                float tip = y + direction * 26 * unit;
                c.drawLine(rail - 7 * unit, tip - direction * 7 * unit, rail, tip, ink);
                c.drawLine(rail + 7 * unit, tip - direction * 7 * unit, rail, tip, ink);
            }
            c.drawCircle(rail, y, 3 * unit, ink);
            int save = c.save();
            c.translate(x, y - 38 * unit);
            c.scale(unit, unit);
            c.drawPath(pointer, ink);
            c.restoreToCount(save);
            ink.setColor(PocketStyle.INK);
            ink.setTextSize(22 * unit);
            c.drawText("Touchpad", x, y + 14 * unit, ink);
            ink.setColor(PocketStyle.MUTED);
            ink.setTextSize(14 * unit);
            c.drawText("Drag to move · Tap to click", x, y + 39 * unit, ink);
            c.drawText("Two fingers to scroll", x, y + 58 * unit, ink);
        }

        void cancel() {
            motion.cancel();
            setPressed(false);
        }

        @Override public boolean onTouchEvent(MotionEvent e) {
            if (!isShown() || !isAttachedToWindow()) { cancel(); return false; }
            boolean click = motion.input(e, edge);
            setPressed(motion.active());
            if (click) performClick();
            return true;
        }

        @Override public boolean performClick() {
            if (!isShown() || !isAttachedToWindow()) return false;
            super.performClick();
            target.tap();
            return true;
        }

        @Override public void onInitializeAccessibilityNodeInfo(AccessibilityNodeInfo info) {
            super.onInitializeAccessibilityNodeInfo(info);
            info.setScrollable(true);
            info.addAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_FORWARD);
            info.addAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_BACKWARD);
        }

        @Override public boolean performAccessibilityAction(int action, Bundle arguments) {
            if (action == AccessibilityNodeInfo.ACTION_SCROLL_FORWARD ||
                    action == AccessibilityNodeInfo.ACTION_SCROLL_BACKWARD) {
                if (!isShown() || !isAttachedToWindow()) return false;
                target.scroll(action == AccessibilityNodeInfo.ACTION_SCROLL_FORWARD ? dp(120) : -dp(120));
                return true;
            }
            return super.performAccessibilityAction(action, arguments);
        }

        @Override protected void onDetachedFromWindow() {
            cancel();
            super.onDetachedFromWindow();
        }
    }
}

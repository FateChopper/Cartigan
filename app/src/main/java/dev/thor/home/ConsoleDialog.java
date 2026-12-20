package dev.thor.home;

import android.app.Dialog;
import android.content.Context;
import android.content.res.ColorStateList;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.ColorDrawable;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.StateListDrawable;
import android.util.DisplayMetrics;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.View;
import android.view.Window;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

import static android.view.ViewGroup.LayoutParams.MATCH_PARENT;
import static android.view.ViewGroup.LayoutParams.WRAP_CONTENT;

/** Native Cartigan sheets. The only shared state is the current color pair. */
final class ConsoleDialog extends Dialog {
    private static int accent = 0xff087b70;
    private static boolean night;
    private final TextView message;
    private Button cancelKey;

    static void setPalette(String hex, boolean dark) {
        night = dark;
        accent = hex != null && hex.matches("#[a-fA-F0-9]{6}")
            ? Color.parseColor(hex) : 0xff087b70;
    }

    private static int dp(Context c, int size) {
        return Math.round(size * c.getResources().getDisplayMetrics().density);
    }

    private static GradientDrawable shape(int fill, int edge, int stroke, int radius) {
        GradientDrawable d = new GradientDrawable();
        d.setColor(fill);
        d.setCornerRadius(radius);
        if (stroke > 0) d.setStroke(stroke, edge);
        return d;
    }

    private static final int[][] STATES = {
        {android.R.attr.state_pressed}, {android.R.attr.state_focused},
        {android.R.attr.state_hovered}, {}
    };

    // Handheld keys use a full-contrast fill for D-pad focus, even on pale themes.
    static void style(Button b, boolean dark) {
        Context c = b.getContext();
        int cap = dark ? 0xff80f4d7 : 0xff143f4c;
        int edge = dark ? 0xff54748a : 0xffabc8cf;
        int face = dark ? 0xff19364a : 0xffffffff;
        int ink = dark ? Color.WHITE : PocketStyle.INK;
        int active = dark ? 0xff072337 : Color.WHITE;
        int round = dp(c, 14);
        StateListDrawable states = new StateListDrawable();
        states.addState(STATES[0], shape(0xffaffeef, 0xff087b70, dp(c, 3), round));
        states.addState(STATES[1], shape(cap, cap, 0, round));
        states.addState(STATES[2], shape(face, cap, dp(c, 3), round));
        states.addState(STATES[3], shape(face, edge, dp(c, 1), round));
        b.setBackgroundTintList(null);
        b.setBackground(states);
        b.setTextColor(new ColorStateList(STATES, new int[]{0xff072337, active, ink, ink}));
        b.setAllCaps(false);
        b.setClickable(true);
        b.setFocusable(true);
        b.setSingleLine(false);
        b.setGravity(Gravity.CENTER);
        b.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
        b.setTextSize(15);
        b.setMinHeight(dp(c, 48));
        b.setMinWidth(0);
        b.setPadding(dp(c, 9), dp(c, 8), dp(c, 9), dp(c, 8));
    }

    private ConsoleDialog(Builder spec) {
        super(spec.host, android.R.style.Theme_Material_Dialog_NoActionBar);
        Context c = getContext();
        DisplayMetrics screen = c.getResources().getDisplayMetrics();
        Window w = getWindow();
        w.setBackgroundDrawable(new ColorDrawable(Color.TRANSPARENT));
        w.setDimAmount(.52f);
        w.setWindowAnimations(0);
        setCanceledOnTouchOutside(true);
        setOnCancelListener(spec.cancel);
        int width = Math.min(dp(c, 560), Math.round(screen.widthPixels * .93f));
        int pad = dp(c, width < dp(c, 380) ? 12 : 18);
        ScrollView scroll = new ScrollView(c);
        scroll.setSaveEnabled(false);
        scroll.setBackground(shape(night ? 0xff0e2032 : 0xfff6fdfd,
            night ? 0xff486579 : 0xffc4e4e4, dp(c, 1), dp(c, 24)));
        scroll.setClipToOutline(true);
        LinearLayout column = new LinearLayout(c);
        column.setOrientation(LinearLayout.VERTICAL);
        column.setPadding(pad, pad, pad, pad);
        scroll.addView(column, MATCH_PARENT, WRAP_CONTENT);

        if (spec.title != null) {
            setTitle(spec.title);
            TextView heading = line(spec.title, 21, true);
            GradientDrawable mark = shape(accent, 0, 0, dp(c, 4));
            mark.setBounds(0, 0, dp(c, 7), dp(c, 22));
            heading.setCompoundDrawablesRelative(mark, null, null, null);
            heading.setCompoundDrawablePadding(dp(c, 10));
            heading.setPadding(0, 0, 0, dp(c, 7));
            column.addView(heading);
        }
        message = line(spec.text, 16, false);
        message.setVisibility(spec.text == null ? View.GONE : View.VISIBLE);
        column.addView(message);
        if (spec.content != null) column.addView(spec.content, MATCH_PARENT, WRAP_CONTENT);
        // Service search and the media shelf limit their result sets to 12 and 32.
        if (spec.items != null) {
            for (int i = 0; i < spec.items.length; i++) {
                Button b = button(spec.items[i], i, spec.choice);
                b.setGravity(Gravity.START | Gravity.CENTER_VERTICAL);
                column.addView(b, slot(c, false, false));
            }
        }
        boolean horizontal = fits(width - 2*pad, dp(c, 8), spec.actions,
                screen.scaledDensity);
        LinearLayout keys = new LinearLayout(c);
        keys.setOrientation(horizontal ? LinearLayout.HORIZONTAL : LinearLayout.VERTICAL);
        for (int i = 0; i < spec.actions.length; i++) {
            if (spec.actions[i] == null) continue;
            int which = -(i+1);
            Button b = button(spec.actions[i], which, spec.handlers[i]);
            if (which == BUTTON_NEGATIVE) cancelKey = b;
            keys.addView(b, slot(c, horizontal, keys.getChildCount() != 0));
        }
        if (keys.getChildCount() > 0) column.addView(keys);
        setContentView(scroll);
        w.setLayout(width, WRAP_CONTENT);
        setOnKeyListener(ConsoleDialog::pad);
    }

    // Stack long choices instead of clipping them on narrow or enlarged displays.
    static boolean fits(int width, int gap, String[] labels, float scale) {
        int count = 0, longest = 0;
        for (String label : labels) {
            if (label == null) continue;
            count++;
            longest = Math.max(longest, label.length());
        }
        return count <= 1 || count * (longest * 8.8f + 22) * scale + (count - 1) * gap <= width;
    }

    private static LinearLayout.LayoutParams slot(Context c, boolean row, boolean after) {
        LinearLayout.LayoutParams p = row ? new LinearLayout.LayoutParams(0, WRAP_CONTENT, 1)
                : new LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT);
        p.topMargin = dp(c, 8);
        if (row && after) p.setMarginStart(dp(c, 8));
        return p;
    }

    private TextView line(String text, int size, boolean bold) {
        TextView v = new TextView(getContext());
        v.setText(text);
        v.setTextSize(size);
        if (bold) v.setTypeface(Typeface.DEFAULT_BOLD);
        v.setTextColor(night ? Color.WHITE : PocketStyle.INK);
        v.setLineSpacing(dp(getContext(), 2), 1);
        return v;
    }

    private Button button(String title, int which, OnClickListener listener) {
        Button b = new Button(getContext(), null, 0);
        style(b, night);
        b.setText(title);
        b.setOnClickListener(v -> {
            if (!isShowing()) return;
            dismiss();
            if (listener != null) listener.onClick(this, which);
        });
        return b;
    }

    void setMessage(String text) {
        message.setText(text);
        message.setVisibility(View.VISIBLE);
    }

    void focusCancel() {
        if (cancelKey != null) cancelKey.requestFocus();
    }

    private final DialogButtons controller = new DialogButtons();

    static boolean pad(android.content.DialogInterface target, int code, KeyEvent event) {
        return target instanceof ConsoleDialog &&
                ((ConsoleDialog) target).controller.onKey(target, code, event);
    }

    static final class Builder {
        private final Context host;
        private String title, text;
        private String[] items;
        private View content;
        private OnCancelListener cancel;
        private OnClickListener choice;
        private final String[] actions = new String[3];
        private final OnClickListener[] handlers = new OnClickListener[3];

        Builder(Context host) { this.host = host; }
        Builder setTitle(String value) { title = value; return this; }
        Builder setMessage(String value) { text = value; return this; }
        Builder setView(View view) { content = view; return this; }
        Builder setOnCancelListener(OnCancelListener listener) { cancel = listener; return this; }
        Builder setItems(String[] labels, OnClickListener listener) {
            items = labels; choice = listener; return this;
        }
        private Builder action(int which, String name, OnClickListener listener) {
            actions[-which-1] = name; handlers[-which-1] = listener; return this;
        }
        Builder setPositiveButton(String t, OnClickListener l) { return action(BUTTON_POSITIVE,t,l); }
        Builder setNegativeButton(String t, OnClickListener l) { return action(BUTTON_NEGATIVE,t,l); }
        Builder setNeutralButton(String t, OnClickListener l) { return action(BUTTON_NEUTRAL,t,l); }
        ConsoleDialog create() { return new ConsoleDialog(this); }
        ConsoleDialog show() { ConsoleDialog d = create(); d.show(); return d; }
    }
}

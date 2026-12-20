package dev.thor.home;

import android.app.Activity;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.view.Gravity;
import android.widget.Button;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.TextView;

import static android.view.ViewGroup.LayoutParams.MATCH_PARENT;
import static android.view.ViewGroup.LayoutParams.WRAP_CONTENT;

/** A lightweight upper-window control strip. It never owns the library or its input field. */
final class AynPanel extends FrameLayout {
    private static final String[] LABELS = {"Wi-Fi", "Bluetooth", "Sound"};
    private static final String[] TILES = {"wifi", "bluetooth", "dnd"};
    private final Button[] keys = new Button[LABELS.length];
    private final Activity host;
    private final Runnable close;
    private int index;

    AynPanel(Activity host, boolean dark, boolean motion, Runnable close) {
        super(host);
        this.host = host;
        this.close = close;
        setBackgroundColor(0x4d071d2a);
        setOnClickListener(v -> close.run());
        setContentDescription("Close quick controls");
        setFocusable(false);
        LinearLayout card = new LinearLayout(host);
        card.setOrientation(LinearLayout.VERTICAL);
        card.setPadding(dp(14), dp(8), dp(14), dp(14));
        card.setClickable(true);
        GradientDrawable paper = new GradientDrawable();
        paper.setColor(dark ? 0xff0e2032 : PocketStyle.PANEL);
        paper.setCornerRadius(dp(24));
        card.setBackground(paper);
        card.setElevation(dp(6));
        int width = Math.min(dp(490), Math.round(host.getResources().getDisplayMetrics().widthPixels * .94f));
        LayoutParams layout = new LayoutParams(width, WRAP_CONTENT, Gravity.CENTER_HORIZONTAL | Gravity.TOP);
        layout.topMargin = dp(18);
        addView(card, layout);
        LinearLayout head = new LinearLayout(host);
        head.setGravity(Gravity.CENTER_VERTICAL);
        TextView title = new TextView(host);
        title.setText("Quick controls");
        title.setTextSize(19);
        title.setTypeface(Typeface.create(NativeType.round(host), Typeface.BOLD));
        title.setTextColor(dark ? Color.WHITE : PocketStyle.INK);
        title.setPadding(dp(6), 0, 0, 0);
        head.addView(title, new LinearLayout.LayoutParams(0, WRAP_CONTENT, 1));
        Button dismiss = new Button(host, null, 0);
        dismiss.setText("B  Close");
        dismiss.setAllCaps(false);
        dismiss.setTextSize(15);
        dismiss.setTextColor(dark ? 0xff90f4da : PocketStyle.ACCENT);
        dismiss.setOnClickListener(v -> close.run());
        dismiss.setFocusable(false);
        head.addView(dismiss, dp(90), dp(48));
        card.addView(head, MATCH_PARENT, WRAP_CONTENT);
        LinearLayout row = new LinearLayout(host);
        for (int i = 0; i < keys.length; ++i) {
            final int position = i;
            Button key = new Button(host, null, 0);
            keys[i] = key;
            key.setText(LABELS[i]);
            key.setTextSize(15);
            key.setTypeface(Typeface.create(NativeType.round(host), Typeface.BOLD));
            key.setGravity(Gravity.CENTER);
            key.setAllCaps(false);
            key.setFocusable(false);
            key.setBackground(PocketStyle.button(host));
            key.setTextColor(PocketStyle.INK);
            key.setOnClickListener(v -> activate(position));
            LinearLayout.LayoutParams cell = new LinearLayout.LayoutParams(0, dp(54), 1);
            cell.setMargins(dp(3), 0, dp(3), 0);
            row.addView(key, cell);
        }
        keys[0].setSelected(true);
        card.addView(row, MATCH_PARENT, WRAP_CONTENT);
        if (motion) {
            DisplayPace.bind(card);
            card.setTranslationY(-dp(12));
            card.setAlpha(.45f);
            card.animate().alpha(1f).translationY(0).setDuration(135).start();
        }
    }

    private int dp(int size) {
        return Math.round(size * getResources().getDisplayMetrics().density);
    }

    private void activate(int position) {
        if (!isShown() || !host.hasWindowFocus()) return;
        close.run();
        SystemPanel.openTile(host, TILES[position]);
    }

    void input(String key) {
        switch (key) {
            case "b": case "quick": close.run(); return;
            case "a": case "start": keys[index].performClick(); return;
            case "left": case "up": case "l": move(-1); break;
            case "right": case "down": case "r": move(1); break;
            default: break;
        }
    }

    private void move(int step) {
        keys[index].setSelected(false);
        index = (index + step + keys.length) % keys.length;
        keys[index].setSelected(true);
    }
}

package dev.thor.home;

import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.Paint;
import android.os.Build;
import android.graphics.drawable.GradientDrawable;
import android.text.TextUtils;
import android.view.Gravity;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import java.util.function.BooleanSupplier;

/** Touch only. Never ask Android for keyboard focus while the game owns the pad. */
final class PlayNotes extends LinearLayout {
    private final BooleanSupplier active;
    private final Runnable back;
    private String key;
    private GameNotes book;
    private SharedPreferences prefs;
    private int generation, ink, paper, face, accent;
    private int editing, cursor;
    private String draft;
    private TextView display, delete, count;
    private boolean confirming, dark;

    PlayNotes(Context context, BooleanSupplier active, Runnable back) {
        super(context);
        this.active = active;
        this.back = back;
        setOrientation(VERTICAL);
        setClickable(true);
        setFocusable(false);
        setSaveFromParentEnabled(false);
        setImportantForAutofill(IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS);
        if (Build.VERSION.SDK_INT >= 30)
            setImportantForContentCapture(IMPORTANT_FOR_CONTENT_CAPTURE_NO_EXCLUDE_DESCENDANTS);
        setPadding(dp(6), dp(6), dp(6), dp(6));
    }

    void open(String notebook, int accent, boolean dark) {
        key = notebook;
        this.accent = accent;
        this.dark = dark;
        paper = dark ? 0xff112435 : 0xffe4f5f4;
        face = dark ? 0xff233f52 : 0xfffcffff;
        ink = dark ? 0xfff1faff : 0xff143343;
        setBackgroundColor(paper);
        prefs = getContext().getSharedPreferences("cartigan_game_notes", Context.MODE_PRIVATE);
        book = new GameNotes(prefs.getString(key, ""));
        setVisibility(VISIBLE);
        list();
    }

    void close() {
        clearPage();
        setVisibility(GONE);
        key = null;
        book = null;
    }

    private void clearPage() {
        generation++;
        removeAllViews();
        display = delete = count = null;
        draft = null;
        confirming = false;
    }

    private int dp(int n) {
        return Math.round(n * getResources().getDisplayMetrics().density);
    }

    private void save() {
        SharedPreferences.Editor writer = prefs.edit();
        if (book.size() == 0) writer.remove(key);
        else writer.putString(key, book.save());
        writer.apply();
    }

    private TextView label(LinearLayout parent, String text, int width, Runnable action) {
        TextView view = new TextView(getContext());
        view.setText(text);
        view.setTextColor(ink);
        view.setTextSize(15);
        view.setTypeface(NativeType.round(getContext()));
        view.setGravity(Gravity.CENTER);
        view.setSingleLine();
        view.setEllipsize(TextUtils.TruncateAt.END);
        view.setPadding(dp(5), 0, dp(5), 0);
        if (action != null) {
            GradientDrawable bg = new GradientDrawable();
            bg.setColor(face);
            bg.setCornerRadius(dp(14));
            bg.setStroke(dp(1), (accent & 0xffffff) | 0x66000000);
            view.setBackground(bg);
            int page = generation;
            view.setOnClickListener(v -> {
                if (page == generation && isShown() && active.getAsBoolean()) action.run();
            });
        }
        view.setFocusable(false);
        LayoutParams lp = new LayoutParams(dp(width), -1, width == 0 ? 1 : 0);
        lp.setMargins(dp(2), dp(2), dp(2), dp(2));
        parent.addView(view, lp);
        return view;
    }

    private LinearLayout row(LinearLayout parent) {
        LinearLayout bar = new LinearLayout(getContext());
        parent.addView(bar, -1, dp(48));
        return bar;
    }

    private void list() { list(0); }

    private void list(int scrollY) {
        clearPage();
        int done = 0;
        for (int i = 0; i < book.size(); i++) if (book.done(i)) done++;
        LinearLayout header = row(this);
        label(header, "‹ Quick", 76, back);
        label(header, "Notes  " + done + "/" + book.size(), 0, null);
        if (book.size() < GameNotes.LIMIT) label(header, "+ Add", 70, () -> edit(book.size()));
        ScrollView scroll = new ScrollView(getContext());
        LinearLayout rows = new LinearLayout(getContext());
        rows.setOrientation(VERTICAL);
        scroll.addView(rows, -1, -2);
        addView(scroll, new LayoutParams(-1, 0, 1));
        if (book.size() == 0) {
            label(row(rows), "Add a note for this game", 0, () -> edit(0));
        }
        for (int i = 0; i < book.size(); i++) {
            int index = i;
            LinearLayout entry = row(rows);
            label(entry, book.done(i) ? "✓" : "○", 48, () -> {
                book.toggle(index);
                save();
                list(scroll.getScrollY());
            }).setContentDescription(book.done(i) ? "Mark incomplete" : "Mark complete");
            TextView text = label(entry, book.text(i), 0, () -> edit(index));
            text.setGravity(Gravity.START | Gravity.CENTER_VERTICAL);
            if (book.done(i)) text.setPaintFlags(text.getPaintFlags() | Paint.STRIKE_THRU_TEXT_FLAG);
        }
        if (scrollY > 0) scroll.post(() -> scroll.scrollTo(0, scrollY));
    }

    private void edit(int index) {
        clearPage();
        editing = index;
        draft = index == book.size() ? "" : book.text(index);
        cursor = draft.length();
        LinearLayout header = row(this);
        label(header, "‹ Done", 68, this::list);
        count = label(header, "", 0, null);
        delete = label(header, "Delete", 82, () -> {
            if (editing == book.size()) return;
            if (!confirming) {
                confirming = true;
                delete.setText("Confirm");
                return;
            }
            book.remove(editing);
            save();
            list();
        });
        display = label(row(this), "", 0, null);
        display.setBackgroundColor(face);
        display.setSingleLine(false);
        display.setMaxLines(2);
        display.setAutoSizeTextTypeUniformWithConfiguration(10, 16, 1, android.util.TypedValue.COMPLEX_UNIT_SP);
        updateText();
        int page = generation;
        KeyDeck deck = new KeyDeck(getContext(), accent, dark, 0, token -> {
            if (page == generation && isShown() && active.getAsBoolean()) press(token);
        });
        deck.touchOnly();
        deck.editor("Done", false, false);
        addView(deck, new LayoutParams(-1, 0, 1));
    }

    void cancelDelete() {
        confirming = false;
        if (delete != null) delete.setText("Delete");
    }

    private void updateText() {
        cancelDelete();
        count.setText(draft.length() + " / " + GameNotes.LENGTH);
        delete.setVisibility(editing < book.size() ? VISIBLE : INVISIBLE);
        int start = Math.max(0, cursor - 20), end = Math.min(draft.length(), cursor + 20);
        display.setText((start > 0 ? "…" : "") + draft.substring(start, cursor)
            + "│" + draft.substring(cursor, end) + (end < draft.length() ? "…" : ""));
    }

    private void press(String token) {
        String old = draft;
        switch (token) {
            case "@enter": case "@hide": list(); return;
            case "@left": cursor = Math.max(0, cursor - 1); break;
            case "@right": cursor = Math.min(draft.length(), cursor + 1); break;
            case "@delete":
                if (cursor > 0) {
                    draft = draft.substring(0, cursor - 1) + draft.substring(cursor);
                    cursor--;
                }
                break;
            default:
                if (token.length() != 1 || draft.length() == GameNotes.LENGTH) return;
                draft = draft.substring(0, cursor) + token + draft.substring(cursor);
                cursor++;
        }
        if (!old.equals(draft) && !draft.trim().isEmpty()) {
            book.write(editing, draft);
            save();
        }
        updateText();
    }
}

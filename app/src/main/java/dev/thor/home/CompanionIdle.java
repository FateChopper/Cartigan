package dev.thor.home;

import android.content.res.ColorStateList;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.graphics.drawable.StateListDrawable;
import android.view.Gravity;
import android.view.MotionEvent;
import android.view.View;
import android.view.accessibility.AccessibilityManager;
import android.widget.Button;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import java.util.function.BooleanSupplier;

/**
 * This layer belongs to the lower Presentation's artwork only. The active WebView
 * is a sibling ABOVE it. Never override system or Window brightness: stock Android
 * 13 offers no public probe that guarantees separate display brightness policy.
 * A percentage is the simulated, undimmed fraction of this layer's pixel values.
 */
final class CompanionIdle extends FrameLayout {
    private final View art, veil;
    private final LinearLayout dock, panel, libraryRow;
    private final PlayApps apps;
    private static final int NOTES = 2, MANUAL = 3;
    private final Key notebook, guide;
    private final PlayNotes notes;
    private PlayManual manual;
    private String notebookKey;
    private boolean startBlack;
    private final Key browse, playing, quick, details, light, back, hide;
    private final boolean compact;
    private final int inset, controlSpace;
    private int page, accent;
    private boolean dark, tracking;
    private float downX, downY;
    private final BooleanSupplier hasLabels, available;
    private boolean session, toolsEnabled, dimEnabled, stayBright, swallowing;
    private long delay, touchStarted = -1;
    private float opacity;
    private boolean dimmed, blackedOut, animate = true;
    private Runnable updateMotion = () -> {};

    void configureMotion(boolean enabled, Runnable changed) {
        animate = enabled;
        updateMotion = changed;
    }

    boolean motionAllowed() { return animate; }
    boolean dimmed() { return dimmed; }
    boolean blackedOut() { return blackedOut; }

    CompanionIdle(View art, BooleanSupplier available, BooleanSupplier hasLabels,
                  Runnable toggleLabels, Runnable dismiss,
                  java.util.function.Predicate<android.content.Intent> launch) {
        super(art.getContext());
        this.art = art;
        this.available = available;
        this.hasLabels = hasLabels;
        // Use the Presentation's density. Keep full-height tabs and trade the
        // outer gutters for three usable Quick rows on high-density panels.
        var screen = getResources().getDisplayMetrics();
        compact = screen.widthPixels < dp(320) || screen.heightPixels < dp(256);
        inset = dp(compact ? 4 : 14);
        controlSpace = dp(48) + inset + dp(4);
        setBackgroundColor(Color.BLACK); // Exposed edges behind the shifted image.
        addView(art, -1, -1);

        dock = new LinearLayout(getContext());
        browse = new Key("Apps", Glyph.TAB, () -> select(-1));
        playing = new Key("Now playing", Glyph.TAB, () -> select(0));
        quick = new Key("Quick", Glyph.TAB, () -> select(1));
        dock.setElevation(dp(4));
        dock.setVisibility(GONE);
        dock.setPadding(dp(3), 0, dp(3), 0);
        for (Key key : new Key[]{browse, playing, quick}) {
            LinearLayout.LayoutParams tab = new LinearLayout.LayoutParams(0, -1, key == playing ? 1.4f : 1f);
            tab.setMargins(dp(2), 0, dp(2), 0);
            dock.addView(key, tab);
        }
        addView(dock, floating(-1, dp(48)));

        panel = new LinearLayout(getContext());
        panel.setGravity(Gravity.CENTER_VERTICAL);
        panel.setOrientation(LinearLayout.VERTICAL);
        panel.setVisibility(GONE);
        panel.setElevation(dp(6));
        panel.setClickable(true); // Keep taps in the gutters off the artwork.
        panel.setFocusable(false);
        int padding = dp(compact ? 2 : 7);
        panel.setPadding(padding, padding, padding, padding);
        details = new Key("Artwork", Glyph.ART, () -> {
            toggleLabels.run();
            refresh();
            select(0);
        });
        light = new Key("Stay bright", Glyph.SUN, () -> {
            stayBright = !stayBright;
            refresh();
        });
        back = new Key("Back", Glyph.BACK, () -> select(0));
        hide = new Key("Hide panel", Glyph.HIDE, dismiss);
        notebook = new Key("Game notes", Glyph.NOTES, () -> select(NOTES));
        guide = new Key("Game manual", Glyph.MANUAL, () -> select(MANUAL));
        libraryRow = addRow(notebook, guide);
        addRow(details, light);
        addRow(back, hide);
        addView(panel, sheet());
        apps = new PlayApps(getContext(), launch);
        apps.setVisibility(GONE);
        apps.setElevation(dp(6));
        addView(apps, sheet());

        notes = new PlayNotes(getContext(),
            () -> session && toolsEnabled && page == NOTES && !dimmed && available.getAsBoolean(),
            () -> select(1));
        notes.setVisibility(GONE);
        notes.setElevation(dp(7));
        addView(notes, -1, -1);

        veil = new View(getContext());
        veil.setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
        veil.setBackgroundColor(Color.BLACK);
        veil.setOutlineProvider(null);
        veil.setElevation(dp(8)); // Must dim even the elevated toggle and dock.
        veil.setAlpha(0);
        addView(veil, -1, -1);
    }

    private int dp(int value) { return Math.round(value * getResources().getDisplayMetrics().density); }

    private LayoutParams floating(int width, int height) {
        LayoutParams box = new LayoutParams(width, height, Gravity.BOTTOM | Gravity.CENTER_HORIZONTAL);
        box.setMargins(inset, 0, inset, inset);
        return box;
    }

    private LayoutParams sheet() {
        LayoutParams box = new LayoutParams(-1, -1, Gravity.CENTER_HORIZONTAL);
        box.setMargins(inset, dp(compact ? 4 : 12), inset, controlSpace);
        return box;
    }

    private LinearLayout addRow(Key first, Key second) {
        LinearLayout row = new LinearLayout(getContext());
        for (Key key : new Key[]{first, second}) {
            LinearLayout.LayoutParams size = new LinearLayout.LayoutParams(0, -1, 1f);
            int x = dp(compact ? 2 : 3), y = dp(compact ? 1 : 3);
            size.setMargins(x, y, x, y);
            row.addView(key, size);
        }
        panel.addView(row, new LinearLayout.LayoutParams(-1, 0, 1f));
        return row;
    }

    boolean showingArt() { return page == 0; }

    private boolean hasManual() {
        return notebookKey != null && ManualStore.uri(getContext(), notebookKey) != null;
    }

    private void exitPage() {
        if (page < 0) apps.close();
        if (page == NOTES) notes.close();
        if (page == MANUAL) manual.close();
        if (page == 1 || page < 0) {
            View sheet = page == 1 ? panel : apps;
            sheet.animate().cancel();
            sheet.setTranslationX(0);
            sheet.setAlpha(1f);
        }
    }

    private void select(int target) {
        if (page == target || !session || !toolsEnabled) return;
        if (target != 0 && !available.getAsBoolean()) return;
        if (target == NOTES && notebookKey == null) return;
        if (target == MANUAL && !hasManual()) {
            guide.setVisibility(GONE);
            return;
        }
        exitPage();
        page = target;
        boolean reading = page == NOTES || page == MANUAL;
        art.setVisibility(reading ? INVISIBLE : VISIBLE);
        art.setEnabled(page == 0);
        dock.setVisibility(reading ? GONE : VISIBLE);
        panel.setVisibility(page == 1 ? VISIBLE : GONE);
        if (page == 1) guide.setVisibility(hasManual() ? VISIBLE : GONE);
        if (page < 0) apps.showApps();
        if (page == NOTES) notes.open(notebookKey, accent, dark);
        if (page == MANUAL) {
            if (manual == null) {
                manual = new PlayManual(getContext(),
                    () -> session && toolsEnabled && page == MANUAL && !dimmed && available.getAsBoolean(),
                    () -> select(1));
                manual.setElevation(dp(7));
                addView(manual, -1, -1);
            }
            manual.open(notebookKey, accent, dark);
        }
        markPage();
        // Move just the incoming sheet. No frame callback or animation per key.
        if (animate && !reading && page != 0) {
            View sheet = page == 1 ? panel : apps;
            sheet.setTranslationX(dp(12) * page);
            sheet.setAlpha(.85f);
            sheet.animate().translationX(0).alpha(1f).setDuration(155).start();
        }
        updateMotion.run();
    }

    private static int tint(int base, int accent, int percent) {
        int keep = 100 - percent;
        return Color.rgb((Color.red(base) * keep + Color.red(accent) * percent) / 100,
            (Color.green(base) * keep + Color.green(accent) * percent) / 100,
            (Color.blue(base) * keep + Color.blue(accent) * percent) / 100);
    }

    private GradientDrawable plate(int top, int bottom, int line, int radius) {
        GradientDrawable shape = new GradientDrawable(GradientDrawable.Orientation.TOP_BOTTOM,
            new int[]{top, bottom});
        shape.setCornerRadius(dp(radius));
        shape.setStroke(dp(1), line);
        return shape;
    }

    private void markPage() {
        browse.setSelected(page < 0);
        playing.setSelected(page == 0);
        quick.setSelected(page > 0);
    }

    private void styleDock() {
        int paper = dark ? 0xff1c2834 : 0xfffbfefe;
        int ink = dark ? 0xfff3f9ff : 0xff183147;
        int edge = tint(paper, accent, 14);
        int line = (ink & 0xffffff) | 0x35000000;
        ColorStateList press = ColorStateList.valueOf((ink & 0xffffff) | 0x22000000);
        dock.setBackground(plate(paper, edge, line, 24));
        // Build both faces once per theme. Swiping only changes selection.
        int[] selected = { android.R.attr.state_selected };
        int[] resting = {};
        int fill = tint(ink, accent, 18);
        ColorStateList text = new ColorStateList(new int[][]{selected, resting}, new int[]{paper, ink});
        for (Key tab : new Key[]{browse, playing, quick}) {
            StateListDrawable face = new StateListDrawable();
            face.addState(selected, plate(fill, fill, fill, 24));
            face.addState(resting, plate(paper, edge, 0, 24));
            tab.setTextColor(text);
            tab.setBackground(new RippleDrawable(press, face, null));
        }
        markPage();
    }

    void style(int accent, boolean dark) {
        this.accent = accent;
        this.dark = dark;
        styleDock();
        int paper = dark ? 0xff1c2834 : 0xfffbfefe;
        int ink = dark ? 0xfff3f9ff : 0xff183147;
        int icon = tint(ink, accent, 36);
        int line = (icon & 0xffffff) | 0x33000000;
        int edge = tint(paper, accent, 10);
        panel.setBackground(plate(edge, tint(paper, accent, 17), line, 24));
        ColorStateList press = ColorStateList.valueOf((ink & 0xffffff) | 0x22000000);
        apps.setBackground(plate(edge, tint(paper, accent, 17), line, 24));
        apps.style(ink, paper);
        for (Key key : new Key[]{details, light, back, hide, notebook, guide}) {
            key.setTextColor(ink);
            key.pen.setColor(icon);
            int face = tint(paper, accent, key == notebook || key == guide ? 14 : 4);
            key.setBackground(new RippleDrawable(press,
                plate(paper, face, line, 16), null));
        }
    }

    private enum Glyph { TAB, ART, INFO, SUN, CLOCK, BACK, HIDE, NOTES, MANUAL }

    /** A native touch target with a small line drawing on a 24-unit grid. */
    private final class Key extends Button {
        private final Paint pen = new Paint(Paint.ANTI_ALIAS_FLAG);
        private Glyph glyph;

        Key(String text, Glyph glyph, Runnable action) {
            super(CompanionIdle.this.getContext(), null, 0);
            this.glyph = glyph;
            pen.setStyle(Paint.Style.STROKE);
            pen.setStrokeWidth(2);
            pen.setStrokeCap(Paint.Cap.ROUND);
            setText(text);
            setTypeface(NativeType.round(getContext()));
            setAllCaps(false);
            setGravity(glyph == Glyph.TAB ? Gravity.CENTER : Gravity.LEFT | Gravity.CENTER_VERTICAL);
            setMaxLines(1);
            if (glyph == Glyph.TAB) setPadding(dp(3), 0, dp(3), 0);
            else setPadding(dp(compact ? 25 : 32), 0, dp(compact ? 3 : 5), 0);
            setAutoSizeTextTypeUniformWithConfiguration(10, 15, 1, android.util.TypedValue.COMPLEX_UNIT_SP);
            setFocusable(false);
            setOnClickListener(v -> {
                if (!session || !toolsEnabled || dimmed || !isShown() || !available.getAsBoolean()) return;
                wake();
                action.run();
                schedule();
            });
        }

        @Override protected void onDraw(Canvas c) {
            super.onDraw(c);
            if (glyph == Glyph.TAB) return;
            c.save();
            float side = dp(compact ? 16 : 19);
            c.translate(dp(compact ? 5 : 8), (getHeight() - side) / 2f);
            c.scale(side / 24, side / 24);
            switch (glyph) {
                case MANUAL:
                    c.drawRoundRect(2, 4, 22, 20, 2, 2, pen);
                    c.drawLine(12, 4, 12, 20, pen);
                    c.drawLine(5, 9, 9, 9, pen);
                    c.drawLine(15, 9, 19, 9, pen);
                    break;
                case NOTES:
                    c.drawRoundRect(4, 2, 20, 22, 3, 3, pen);
                    c.drawLine(8, 8, 16, 8, pen);
                    c.drawLine(8, 12, 16, 12, pen);
                    c.drawLine(8, 16, 13, 16, pen);
                    break;
                case ART:
                    c.drawRoundRect(2, 4, 22, 20, 3, 3, pen);
                    c.drawCircle(8, 9, 1, pen);
                    c.drawLine(6, 18, 14, 10, pen);
                    c.drawLine(14, 10, 21, 17, pen);
                    break;
                case INFO:
                    c.drawCircle(12, 12, 9, pen);
                    c.drawPoint(12, 8, pen);
                    c.drawLine(12, 12, 12, 16, pen);
                    break;
                case SUN:
                    c.drawCircle(12, 12, 4.5f, pen);
                    for (int i = 0; i < 8; i++) {
                        c.drawLine(12, 2, 12, 4, pen);
                        c.rotate(45, 12, 12);
                    }
                    break;
                case CLOCK:
                    c.drawCircle(12, 12, 9, pen);
                    c.drawLine(12, 7, 12, 12, pen);
                    c.drawLine(12, 12, 16, 14, pen);
                    break;
                case BACK:
                    c.drawLine(4, 12, 20, 12, pen);
                    c.drawLine(4, 12, 11, 5, pen);
                    c.drawLine(4, 12, 11, 19, pen);
                    break;
                case HIDE:
                    c.drawLine(5, 7, 12, 14, pen);
                    c.drawLine(12, 14, 19, 7, pen);
                    c.drawLine(4, 19, 20, 19, pen);
            }
            c.restore();
        }
    }

    private int blackTicks, ticksLeft;
    void start(boolean tools, boolean dim, int percent, int seconds, int minutes,
               String key, boolean black) {
        blackTicks = minutes == 1 || minutes == 3 || minutes == 5 || minutes == 15 ? minutes*3 : 0;
        stop();
        if (!available.getAsBoolean()) return;
        session = true;
        toolsEnabled = tools;
        stayBright = false;
        notebookKey = key;
        notebook.setVisibility(key == null ? GONE : VISIBLE);
        libraryRow.setVisibility(key == null ? GONE : VISIBLE);
        guide.setVisibility(GONE);
        startBlack = black;
        dimEnabled = dim || black;
        delay = Math.max(5, Math.min(3600, seconds)) * 1000L;
        opacity = 1f - Math.max(3, Math.min(20, percent)) / 100f;
        dock.setVisibility(tools ? VISIBLE : GONE);
        if (tools) markPage();
        light.setVisibility(dimEnabled ? VISIBLE : GONE);
        refresh();
        if (startBlack) darken();
        else schedule();
    }
    int controlHeight() { return session && toolsEnabled ? controlSpace : 0; }
    boolean inSession() { return session; }

    void refresh() {
        boolean labeled = hasLabels.getAsBoolean();
        details.glyph = labeled ? Glyph.ART : Glyph.INFO;
        details.setText(labeled ? "Artwork" : "Details");
        light.glyph = stayBright ? Glyph.CLOCK : Glyph.SUN;
        light.setText(stayBright ? "Auto dim" : "Stay bright");
    }

    private final Runnable idle = this::darken;
    private final Runnable shift = this::advanceShift;
    private int shiftStep;

    // Two centered triangles with 24- and 20-step periods share a 120-step cycle.
    // View translations are physical pixels, independent of density or animator scale.
    private static int triangle(int step, int amplitude) {
        int phase = (step + amplitude) % (4 * amplitude);
        return amplitude - Math.abs(phase - 2 * amplitude);
    }

    private void placeContent(int x, int y) {
        for (int i = 0; i < getChildCount(); i++) {
            View layer = getChildAt(i);
            if (layer == veil) continue;
            layer.setTranslationX(x);
            layer.setTranslationY(y);
        }
    }

    private void advanceShift() {
        removeCallbacks(shift);
        if (!session || !dimmed) return;
        if (!isShown() || getWindowVisibility() != VISIBLE) {
            wake();
            return;
        }
        if (!available.getAsBoolean()) {
            stop();
            return;
        }
        // A shift occurs immediately on dim, then at 20-second intervals.
        // Once black there is no reason to keep waking up to move hidden art.
        if (blackTicks != 0 && ticksLeft-- <= 0) {
            blackedOut = true;
            updateMotion.run();
            if (animate) veil.animate().alpha(1f).setDuration(850).start();
            else veil.setAlpha(1f);
            return;
        }
        shiftStep = shiftStep % 120 + 1;
        placeContent(triangle(shiftStep, 6), triangle(shiftStep, 5));
        postDelayed(shift, 20_000L);
    }

    private void darken() {
        removeCallbacks(idle);
        if (!session || dimmed || touchStarted >= 0 || stayBright || !dimEnabled || !isShown() || getWindowVisibility() != VISIBLE) return;
        if (!available.getAsBoolean()) {
            stop();
            return;
        }
        AccessibilityManager am = getContext().getSystemService(AccessibilityManager.class);
        if (am != null && am.isTouchExplorationEnabled()) return;
        // Leave the touch editor under the veil so idle cannot dismiss a draft.
        if (page == NOTES) notes.cancelDelete();
        else if (page != 0 && page != MANUAL) select(0);
        if (startBlack) {
            dimmed = blackedOut = true;
            veil.setAlpha(1f);
            updateMotion.run();
            return;
        }
        // Stop the object before the fade, including its first zero-alpha frame.
        ticksLeft = blackTicks;
        dimmed = true;
        updateMotion.run();
        advanceShift();
        if (!dimmed) return;
        if (animate) veil.animate().alpha(opacity).setDuration(850).start();
        else veil.setAlpha(opacity);
    }

    private void schedule() {
        removeCallbacks(idle);
        if (session && dimEnabled && !stayBright && touchStarted < 0 && !dimmed
                && isShown() && getWindowVisibility() == VISIBLE) postDelayed(idle, delay);
    }

    private void wake() {
        removeCallbacks(idle);
        removeCallbacks(shift);
        if (dimmed) {
            shiftStep = 0;
            placeContent(0, 0);
            dimmed = blackedOut = false;
            updateMotion.run();
        }
        veil.animate().cancel();
        veil.setAlpha(0);
    }

    void stop() {
        if (session) interruptTouch();
        session = false;
        wake();
        exitPage();
        art.setVisibility(VISIBLE);
        art.setEnabled(true);
        notebookKey = null;
        startBlack = false;
        page = 0;
        dock.setVisibility(GONE);
        panel.setVisibility(GONE);
    }

    private void interruptTouch() {
        // Cancel a posted click or artwork long press before a handoff.
        cancelPendingInputEvents();
        if (touchStarted >= 0) swallowing = true;
        touchStarted = -1;
        tracking = false;
    }

    private void cancelPress(MotionEvent event) {
        MotionEvent cancel = MotionEvent.obtain(event);
        cancel.setAction(MotionEvent.ACTION_CANCEL);
        super.dispatchTouchEvent(cancel);
        cancel.recycle();
        swallowing = true;
        tracking = false;
    }

    @Override public boolean dispatchTouchEvent(MotionEvent event) {
        int action = event.getActionMasked();
        if (!session) {
            if (action == MotionEvent.ACTION_DOWN) swallowing = false;
            return swallowing || super.dispatchTouchEvent(event);
        }
        if (action == MotionEvent.ACTION_DOWN) {
            touchStarted = event.getDownTime();
            // Wake first, never let an unseen shortcut fire through the veil.
            swallowing = dimmed || veil.getAlpha() > .01f;
            tracking = toolsEnabled && page != NOTES && page != MANUAL && !swallowing;
            downX = event.getX();
            downY = event.getY();
            wake();
        } else if (touchStarted < 0 ||
                (action != MotionEvent.ACTION_CANCEL && event.getDownTime() != touchStarted)) {
            // Ignore releases from a former session. Synthetic cancels may
            // have a new timestamp and must still reset the idle timer.
            return true;
        } else if (!swallowing && page != NOTES && page != MANUAL && event.getPointerCount() > 1) {
            // Do not split a two-finger swipe across two actionable tiles.
            cancelPress(event);
        } else if (tracking && (action == MotionEvent.ACTION_MOVE || action == MotionEvent.ACTION_UP)) {
            float dx = event.getX() - downX, dy = Math.abs(event.getY() - downY);
            if (dy > dp(16) && dy >= Math.abs(dx)) tracking = false;
            else if (Math.abs(dx) >= dp(44) && Math.abs(dx) > dy * 1.6f) {
                // Cancel the child press before changing sheets, including an
                // Apps tile that would otherwise receive the release.
                cancelPress(event);
                select(Math.max(-1, Math.min(1, page + (dx > 0 ? -1 : 1))));
            }
        }
        boolean handled = swallowing || super.dispatchTouchEvent(event);
        if (action == MotionEvent.ACTION_UP || action == MotionEvent.ACTION_CANCEL) {
            touchStarted = -1;
            swallowing = tracking = false;
            schedule();
        }
        return handled || action == MotionEvent.ACTION_DOWN;
    }

    @Override public boolean dispatchHoverEvent(MotionEvent event) {
        if (session) {
            wake();
            schedule();
        }
        return super.dispatchHoverEvent(event);
    }

    private void visibilityChanged(int visibility) {
        if (!session) return;
        if (visibility != VISIBLE) {
            // A lid close or display handoff can drop the final UP. Clear
            // the hold for the next idle timer and discard any late release.
            interruptTouch();
            select(0);
        }
        wake();
        if (visibility == VISIBLE) {
            if (startBlack && !stayBright) darken();
            else schedule();
        }
    }

    @Override protected void onVisibilityChanged(View changed, int visibility) {
        super.onVisibilityChanged(changed, visibility);
        visibilityChanged(visibility);
    }

    @Override protected void onWindowVisibilityChanged(int visibility) {
        super.onWindowVisibilityChanged(visibility);
        visibilityChanged(visibility);
    }

    @Override protected void onDetachedFromWindow() {
        stop();
        super.onDetachedFromWindow();
    }
}

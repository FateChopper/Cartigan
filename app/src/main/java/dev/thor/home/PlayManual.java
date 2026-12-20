package dev.thor.home;

import android.content.Context;
import android.content.SharedPreferences;
import android.content.res.ColorStateList;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.RectF;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.graphics.pdf.PdfRenderer;
import android.net.Uri;
import android.os.Handler;
import android.os.Looper;
import android.os.ParcelFileDescriptor;
import android.view.Gravity;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewConfiguration;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.TextView;
import java.io.IOException;
import java.lang.ref.WeakReference;
import java.util.concurrent.ArrayBlockingQueue;
import java.util.concurrent.RejectedExecutionException;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;
import java.util.function.BooleanSupplier;

/** The game keeps controller focus. Only touches inside the lower panel drive this reader. */
final class PlayManual extends LinearLayout {
    private static final ThreadPoolExecutor WORKER = new ThreadPoolExecutor(
            1, 1, 10, TimeUnit.SECONDS, new ArrayBlockingQueue<>(2));
    static { WORKER.allowCoreThreadTimeOut(true); }
    private static final Handler MAIN = new Handler(Looper.getMainLooper());

    private final BooleanSupplier active;
    private final Paper paper;
    private final TextView previous, next, zoom, count, notice;
    private PageJob loading;
    private String key;
    private int page, pages, requested;

    PlayManual(Context context, BooleanSupplier active, Runnable back) {
        super(context);
        this.active = active;
        setVisibility(GONE);
        setOrientation(VERTICAL);
        setClickable(true);
        setFocusable(false);
        setDescendantFocusability(FOCUS_BLOCK_DESCENDANTS);
        setSaveFromParentEnabled(false);
        setPadding(dp(4), dp(3), dp(4), dp(3));
        LinearLayout header = row();
        label(header, "‹ Quick", back);
        label(header, "Game manual", null);
        zoom = label(header, "Width", this::cycle);

        FrameLayout center = new FrameLayout(context);
        addView(center, new LayoutParams(-1, 0, 1));
        paper = new Paper(context);
        center.addView(paper, -1, -1);
        notice = text();
        notice.setMaxLines(3);
        center.addView(notice, -1, -1);
        notice.setOnClickListener(v -> {
            if (ready() && paper.bitmap == null) load(requested);
        });
        notice.setFocusable(false);
        LinearLayout footer = row();
        previous = label(footer, "‹ Prev", () -> load(page - 1));
        count = label(footer, "", null);
        next = label(footer, "Next ›", () -> load(page + 1));
    }

    private int dp(int n) { return Math.round(n * getResources().getDisplayMetrics().density); }

    private LinearLayout row() {
        LinearLayout row = new LinearLayout(getContext());
        addView(row, -1, dp(48));
        return row;
    }

    private TextView text() {
        TextView text = new TextView(getContext());
        text.setTypeface(NativeType.round(getContext()));
        text.setGravity(Gravity.CENTER);
        text.setAutoSizeTextTypeUniformWithConfiguration(10, 15, 1, android.util.TypedValue.COMPLEX_UNIT_SP);
        text.setPadding(dp(3), 0, dp(3), 0);
        return text;
    }

    private TextView label(LinearLayout row, String caption, Runnable action) {
        TextView text = text();
        text.setText(caption);
        text.setSingleLine();
        if (action != null) text.setOnClickListener(v -> {
            if (usable() && v.isEnabled()) action.run();
        });
        text.setFocusable(false);
        LayoutParams box = new LayoutParams(0, -1, action == null ? 1.35f : 1f);
        box.setMargins(dp(3), dp(2), dp(3), dp(2));
        row.addView(text, box);
        return text;
    }

    private boolean usable() { return key != null && isShown() && active.getAsBoolean(); }
    private boolean ready() { return usable() && loading == null; }

    void open(String notebookKey, int accent, boolean dark) {
        close();
        if (notebookKey == null) return;
        key = notebookKey;
        int ink = dark ? 0xfff1faff : 0xff143343;
        setBackgroundColor(dark ? 0xff112435 : 0xffe4f5f4);
        notice.setTextColor(ink);
        for (int i : new int[]{0, 2}) {
            LinearLayout row = (LinearLayout) getChildAt(i);
            for (int j = 0; j < row.getChildCount(); j++) {
                TextView text = (TextView) row.getChildAt(j);
                text.setTextColor(ink);
                if (!text.isClickable()) continue;
                GradientDrawable face = new GradientDrawable();
                face.setCornerRadius(dp(14));
                face.setColor(dark ? 0xff233f52 : 0xfffcffff);
                face.setStroke(dp(1), (accent & 0xffffff) | 0x66000000);
                text.setBackground(new RippleDrawable(ColorStateList.valueOf(
                        (accent & 0xffffff) | 0x44000000), face, null));
            }
        }
        paper.mode = 0;
        setVisibility(VISIBLE);
        load(-1);
    }

    void close() {
        cancelPendingInputEvents();
        setVisibility(GONE);
        key = null;
        if (loading != null) {
            loading.cancelled = true;
            WORKER.remove(loading);
            loading = null;
        }
        paper.show(null);
        page = pages = 0;
    }

    @Override protected void onDetachedFromWindow() {
        close();
        super.onDetachedFromWindow();
    }

    private static void enable(TextView button, boolean enabled) {
        button.setEnabled(enabled);
        button.setAlpha(enabled ? 1f : .46f);
    }

    private void controls() {
        boolean shown = paper.bitmap != null;
        boolean navigable = loading == null && pages > 0;
        count.setText(navigable ? (page + 1) + " / " + pages : "—");
        enable(previous, navigable && page > 0);
        enable(next, navigable && page + 1 < pages);
        enable(zoom, shown);
        zoom.setText(paper.nextMode() == 1 ? "Width" : paper.nextMode() == 2 ? "2×" : "Fit");
    }

    private void cycle() {
        if (!ready() || paper.bitmap == null) return;
        paper.zoom(paper.nextMode(), paper.getWidth() * .5f, paper.getHeight() * .5f);
    }

    private void load(int index) {
        if (loading != null || key == null) return;
        requested = index;
        paper.show(null);
        loading = new PageJob(this, key, index);
        controls();
        notice.setVisibility(VISIBLE);
        notice.setText("Opening page…");
        try { WORKER.execute(loading); }
        catch (RejectedExecutionException busy) { finish(loading); }
    }

    private void finish(PageJob job) {
        if (loading != job) {
            job.discard();
            return;
        }
        loading = null;
        page = job.page;
        pages = job.pages;
        if (job.bitmap == null) {
            // A damaged page must not trap the reader or overwrite its last good bookmark.
            controls();
            notice.setText(pages > 1 ? "Can’t show this page. Tap to retry or change pages."
                    : "Can’t open the manual. Tap to retry.\nCheck the attached PDF in game details.");
            return;
        }
        paper.show(job.bitmap);
        notice.setVisibility(GONE);
        controls();
        SharedPreferences prefs = job.prefs;
        prefs.edit().putString("positions", ManualPage.remember(
                prefs.getString("positions", ""), job.id, page)).apply();
    }

    // A job owns its renderer, descriptor and unpublished bitmap. Never retain the Activity
    // across a slow file read, or touch PdfRenderer on the UI thread when a session ends.
    private static final class PageJob implements Runnable {
        final WeakReference<PlayManual> owner;
        final Context app;
        final String key;
        final int requested;
        volatile boolean cancelled;
        SharedPreferences prefs;
        String id;
        int pages, page;
        Bitmap bitmap;

        PageJob(PlayManual view, String key, int requested) {
            owner = new WeakReference<>(view);
            app = view.getContext().getApplicationContext();
            this.key = key;
            this.requested = requested;
        }

        private PdfRenderer renderer(Uri uri) throws IOException {
            ParcelFileDescriptor file = app.getContentResolver().openFileDescriptor(uri, "r");
            if (file == null) throw new IOException("No file");
            try { return new PdfRenderer(file); }
            catch (IOException | RuntimeException | Error failure) {
                file.close();
                throw failure;
            }
        }

        private void read() throws IOException {
            Uri uri = ManualStore.uri(app, key);
            if (uri == null || cancelled) return;
            id = ManualPage.bookmark(key, uri.toString());
            prefs = app.getSharedPreferences("cartigan_manual_pages", Context.MODE_PRIVATE);
            int start = requested < 0 ? ManualPage.resume(prefs.getString("positions", ""), id) : requested;
            try (PdfRenderer pdf = renderer(uri)) {
                pages = pdf.getPageCount();
                page = ManualPage.index(start, pages);
                if (cancelled) return;
                try (PdfRenderer.Page source = pdf.openPage(page)) {
                    int[] size = ManualPage.raster(source.getWidth(), source.getHeight());
                    bitmap = Bitmap.createBitmap(size[0], size[1], Bitmap.Config.ARGB_8888);
                    bitmap.eraseColor(Color.WHITE);
                    source.render(bitmap, null, null, PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY);
                }
            }
        }

        void discard() {
            if (bitmap != null) bitmap.recycle();
            bitmap = null;
        }

        public void run() {
            try { if (!cancelled) read(); }
            catch (IOException | RuntimeException | OutOfMemoryError failed) { discard(); }
            if (cancelled || !MAIN.post(() -> {
                PlayManual view = owner.get();
                if (view == null) discard();
                else view.finish(this);
            })) discard();
        }
    }

    private final class Paper extends View {
        private final Paint paint = new Paint(Paint.FILTER_BITMAP_FLAG);
        private final RectF rect = new RectF();
        private final int slop, tapRadius;
        private float fromX, fromY, left, top, tapX, tapY;
        private long lastTap = -1;
        private boolean tracking, moved, vertical;
        private Bitmap bitmap;
        private int mode;

        Paper(Context context) {
            super(context);
            ViewConfiguration config = ViewConfiguration.get(context);
            slop = config.getScaledTouchSlop();
            tapRadius = config.getScaledDoubleTapSlop();
            setClickable(true);
            setFocusable(false);
        }

        void show(Bitmap value) {
            bitmap = value;
            reset();
        }

        @Override protected void onSizeChanged(int w, int h, int oldWidth, int oldHeight) {
            reset();
            if (bitmap != null) controls();
        }

        int nextMode() {
            if (mode == 2) return 0;
            // Landscape pages often already occupy the full width when fitted.
            return mode == 0 && rect.width() + 1 < getWidth() ? 1 : 2;
        }

        void reset() {
            tracking = false;
            lastTap = -1;
            if (bitmap != null) arrange(false, 0, 0);
            else invalidate();
        }

        void zoom(int target, float x, float y) {
            boolean retain = target != 0 && (mode != 0 || target == 2) && !rect.isEmpty();
            mode = target;
            tracking = false;
            lastTap = -1;
            arrange(retain, x, y);
            controls();
        }

        private void arrange(boolean retain, float x, float y) {
            float width = (float) getWidth() / bitmap.getWidth();
            float height = (float) getHeight() / bitmap.getHeight();
            float scale = mode == 0 ? Math.min(width, height) : mode == 1 ? width : 2f * width;
            float w = bitmap.getWidth() * scale, h = bitmap.getHeight() * scale;
            float l = retain ? ManualPage.focus(x, rect.left, rect.width(), getWidth(), w) : 0;
            float t = retain ? ManualPage.focus(y, rect.top, rect.height(), getHeight(), h) : 0;
            rect.set(0, 0, w, h);
            position(l, t);
            setContentDescription(mode == 0 ? "Swipe for a page or double tap to zoom"
                    : "Drag to read or double tap to fit the page");
        }

        private void position(float x, float y) {
            rect.offsetTo(ManualPage.clamp(x, getWidth(), rect.width()),
                    ManualPage.clamp(y, getHeight(), rect.height()));
            invalidate();
        }

        @Override protected void onDraw(Canvas canvas) {
            if (bitmap != null) canvas.drawBitmap(bitmap, null, rect, paint);
        }

        @Override public boolean performClick() {
            super.performClick();
            cycle();
            return true;
        }

        @Override public boolean onTouchEvent(MotionEvent e) {
            int action = e.getActionMasked();
            if (!ready() || bitmap == null || e.getPointerCount() != 1 || action == MotionEvent.ACTION_CANCEL) {
                tracking = false;
                lastTap = -1;
                return action != MotionEvent.ACTION_DOWN;
            }
            float x = e.getX(), y = e.getY();
            if (action == MotionEvent.ACTION_DOWN) {
                fromX = x;
                fromY = y;
                left = rect.left;
                top = rect.top;
                tracking = true;
                moved = vertical = false;
                return true;
            }
            if (!tracking) return true;
            float dx = x - fromX, dy = y - fromY;
            if (!moved && dx * dx + dy * dy > slop * slop) {
                moved = true;
                lastTap = -1;
                vertical = Math.abs(dy) >= Math.abs(dx);
            }
            if (moved && mode != 0) position(left + dx, top + dy);
            if (action != MotionEvent.ACTION_UP) return true;
            tracking = false;
            if (moved) {
                if (mode == 0 && !vertical) {
                    int step = ManualPage.turn(dx, dy, Math.max(dp(36), getWidth() * .12f));
                    if (step != 0 && page + step >= 0 && page + step < pages) load(page + step);
                }
            } else if (!rect.contains(x, y) || e.getEventTime() - e.getDownTime() >= ViewConfiguration.getLongPressTimeout()) {
                lastTap = -1;
            } else if (lastTap >= 0 && e.getEventTime() - lastTap <= ViewConfiguration.getDoubleTapTimeout()
                    && Math.hypot(x - tapX, y - tapY) <= tapRadius) {
                zoom(mode == 0 ? 2 : 0, x, y);
            } else {
                lastTap = e.getEventTime();
                tapX = x;
                tapY = y;
            }
            return true;
        }
    }
}

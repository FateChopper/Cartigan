package dev.thor.cartigan;

import android.annotation.SuppressLint;
import android.app.Activity;
import android.app.Presentation;
import android.content.Context;
import android.content.ContextWrapper;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.ColorSpace;
import android.graphics.Matrix;
import android.graphics.Outline;
import android.graphics.Paint;
import android.graphics.PixelFormat;
import android.graphics.RectF;
import android.graphics.drawable.ColorDrawable;
import android.hardware.HardwareBuffer;
import android.hardware.display.VirtualDisplay;
import android.media.Image;
import android.media.ImageReader;
import android.os.Build;
import android.os.Handler;
import android.os.HandlerThread;
import android.os.Looper;
import android.view.GestureDetector;
import android.view.MotionEvent;
import android.view.ScaleGestureDetector;
import android.view.View;
import android.view.ViewGroup;
import android.view.ViewOutlineProvider;
import android.view.WindowManager;
import android.widget.FrameLayout;
import java.time.Duration;
import java.util.ArrayDeque;
import java.util.concurrent.atomic.AtomicReference;

/**
 * Something that shows on both screens at once, like a website on a DS: all of it above, and a part of it
 * close up below. It lives on a screen that only Cartigan has, twice as fine as the upper one, so the close-up
 * is sharp. Both real screens show the pictures of that screen as they are, without a copy.
 */
final class Twin {
    /** What a finger on the close-up does. Places are in pixels of the hidden screen. */
    interface Finger {
        void down();
        void tap(float x, float y);
        /** The close-up is at the edge, so the page itself moves by this much. */
        void push(float x, float y, float down);
        /** A finger on the upper screen, where it is on the page. */
        void above(MotionEvent event);
    }

    /** Pixels of the hidden screen for each one of the upper screen, across and down. */
    static final int FINER = 2;
    /** Pictures that can be under way, and those that stay because a screen may still draw them. */
    private static final int PICTURES = 6, KEPT = 2;
    /** How large the close-up can get, in its own pixels for each one of the hidden screen. */
    private static final float LARGEST = 2.4f, USUAL = 0.75f;
    /** How much of its speed is left a second after a finger let go. */
    private static final double GLIDES = 0.018;

    /** Where the page goes. */
    final FrameLayout room;
    private final Context own;
    private final int width, height;
    private final Finger finger;
    private final Presentation hidden;
    private final VirtualDisplay display;
    private final ImageReader reader;
    private final HandlerThread thread = new HandlerThread("page");
    private final Handler main = new Handler(Looper.getMainLooper());
    private final AtomicReference<Picture> next = new AtomicReference<>();
    private final ArrayDeque<Picture> shown = new ArrayDeque<>();
    private final Whole whole;
    private final Close close;
    private volatile boolean gone;
    private float pointerX, pointerY;
    private boolean points;

    private record Picture(Image image, Bitmap bitmap) {
        void drop() {
            bitmap.recycle();
            image.close();
        }
    }

    /** Throws a RuntimeException on a device that can't do it. `place` is where the close-up is on the lower screen. */
    @SuppressLint("WrongConstant")
    Twin(Activity activity, View over, View below, RectF place, float round, Finger finger) {
        this.finger = finger;
        width = over.getWidth() * FINER;
        height = over.getHeight() * FINER;
        if (width < 640 || height < 360) throw new IllegalStateException("no upper screen");
        reader = ImageReader.newInstance(width, height, PixelFormat.RGBA_8888, PICTURES, HardwareBuffer.USAGE_GPU_SAMPLED_IMAGE);
        thread.start();
        reader.setOnImageAvailableListener(this::take, new Handler(thread.getLooper()));
        VirtualDisplay display = null;
        Presentation hidden = null;
        try {
            int fine = over.getResources().getDisplayMetrics().densityDpi * FINER;
            display = Displays.manager(activity).createVirtualDisplay("Cartigan page", width, height, fine, reader.getSurface(), 0);
            if (display == null) throw new IllegalStateException("no hidden screen");
            hidden = new Presentation(activity, display.getDisplay());
            hidden.setCancelable(false);
            hidden.getWindow().setBackgroundDrawable(new ColorDrawable(Color.WHITE));
            // The buttons stay with Cartigan's own window.
            hidden.getWindow().addFlags(WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE | WindowManager.LayoutParams.FLAG_HARDWARE_ACCELERATED);
            room = new FrameLayout(hidden.getContext());
            own = new Own(hidden.getContext(), activity);
            hidden.setContentView(room, new ViewGroup.LayoutParams(-1, -1));
            hidden.show();
        } catch (RuntimeException refused) {
            if (hidden != null) hidden.dismiss();
            if (display != null) display.release();
            thread.quitSafely();
            reader.close();
            throw refused;
        }
        this.display = display;
        this.hidden = hidden;
        whole = new Whole(over.getContext());
        close = new Close(below.getContext(), round);
        root(over).addView(whole, new FrameLayout.LayoutParams(-1, -1));
        FrameLayout.LayoutParams at = new FrameLayout.LayoutParams(Math.round(place.width()), Math.round(place.height()));
        at.leftMargin = Math.round(place.left);
        at.topMargin = Math.round(place.top);
        root(below).addView(close, at);
    }

    static ViewGroup root(View view) { return view.getRootView().findViewById(android.R.id.content); }

    /** Whether it is still in these windows. */
    boolean isOn(View over, View below) {
        return whole.getParent() == root(over) && close.getParent() == root(below);
    }

    /**
     * For a page on the hidden screen. What Android opens for it, like a choice of dates, needs the window of the
     * activity: nobody could see or press it on the hidden one, and Android wouldn't even let it open there.
     */
    Context context() { return own; }

    private static final class Own extends ContextWrapper {
        private final Activity activity;

        Own(Context hidden, Activity activity) {
            super(hidden);
            this.activity = activity;
        }

        @Override public Object getSystemService(String name) {
            if (WINDOW_SERVICE.equals(name)) {
                for (StackTraceElement call : Thread.currentThread().getStackTrace()) {
                    if (call.getClassName().equals("android.app.Dialog")) return activity.getSystemService(name);
                }
            }
            return super.getSystemService(name);
        }
    }

    /** Whether a picture of the page came yet. */
    boolean works() { return !shown.isEmpty(); }

    void show(boolean above, boolean below) {
        fade(whole, above);
        fade(close, below);
        points = below;
        if (!below) close.halt();
    }

    private static void fade(View view, boolean in) {
        view.animate().cancel();
        if (in) {
            view.setVisibility(View.VISIBLE);
            view.animate().alpha(1).setDuration(200).withEndAction(null);
        } else {
            view.animate().alpha(0).setDuration(160).withEndAction(() -> view.setVisibility(View.INVISIBLE));
        }
    }

    /** The pointer is there now, and the close-up goes along. */
    void point(float x, float y, boolean follow) {
        pointerX = x;
        pointerY = y;
        if (follow) close.follow(x, y);
        redraw();
    }

    void press() { close.press(); }

    /** Lets both parts go, and then everything behind them. */
    void leave(boolean slowly) {
        show(false, false);
        if (slowly) main.postDelayed(this::release, 180);
        else release();
    }

    private void release() {
        if (gone) return;
        gone = true;
        for (View view : new View[] {whole, close}) {
            view.animate().cancel();
            if (view.getParent() instanceof ViewGroup parent) parent.removeView(view);
        }
        room.removeAllViews();
        hidden.dismiss();
        display.release();
        // Nothing takes a picture any more once the thread is through with what it has.
        new Handler(thread.getLooper()).post(() -> main.post(() -> {
            thread.quitSafely();
            Picture last = next.getAndSet(null);
            if (last != null) last.drop();
            while (!shown.isEmpty()) shown.poll().drop();
            reader.close();
        }));
    }

    // Pictures ----------------------------------------------------------------------------------

    /** On the thread for pictures. */
    private void take(ImageReader from) {
        if (gone) return;
        Image image = null;
        try {
            image = from.acquireLatestImage();
            if (image == null) return;
            if (Build.VERSION.SDK_INT >= 33) {
                // Android may still be drawing it.
                try (android.hardware.SyncFence drawn = image.getFence()) {
                    drawn.await(Duration.ofMillis(60));
                }
            }
            Bitmap bitmap;
            try (HardwareBuffer buffer = image.getHardwareBuffer()) {
                bitmap = buffer == null ? null : Bitmap.wrapHardwareBuffer(buffer, ColorSpace.get(ColorSpace.Named.SRGB));
            }
            if (bitmap == null) {
                image.close();
                return;
            }
            Picture late = next.getAndSet(new Picture(image, bitmap));
            if (late != null) late.drop();
            else main.post(this::turn);
        } catch (java.io.IOException | RuntimeException odd) {
            // The next picture may be fine. Without any there is the pad, see Surf.
            if (image != null) image.close();
        }
    }

    /** Both screens go on to the latest picture. */
    private void turn() {
        Picture latest = next.getAndSet(null);
        if (latest == null) return;
        shown.add(latest);
        while (shown.size() > KEPT + 1) shown.poll().drop();
        redraw();
    }

    private void redraw() {
        whole.postInvalidateOnAnimation();
        close.postInvalidateOnAnimation();
    }

    private void draw(Canvas canvas, Matrix at, Paint paint) {
        Picture latest = shown.peekLast();
        if (latest != null) canvas.drawBitmap(latest.bitmap, at, paint);
    }

    /** All of the page, with a frame around the part that is below. */
    private final class Whole extends View {
        private final Matrix at = new Matrix();
        private final Paint smooth = new Paint(Paint.FILTER_BITMAP_FLAG), line = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Pointer pointer;
        private final RectF frame = new RectF();

        Whole(Context context) {
            super(context);
            pointer = new Pointer(Pointer.unit(context));
            line.setStyle(Paint.Style.STROKE);
            setBackgroundColor(Color.WHITE);
            setAlpha(0);
            setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
        }

        @SuppressLint("ClickableViewAccessibility")
        @Override public boolean onTouchEvent(MotionEvent event) {
            MotionEvent there = MotionEvent.obtain(event);
            Matrix larger = new Matrix();
            larger.setScale(width / (float) getWidth(), height / (float) getHeight());
            there.transform(larger);
            finger.above(there);
            there.recycle();
            return true;
        }

        @Override protected void onDraw(Canvas canvas) {
            float size = getWidth() / (float) width;
            at.setScale(size, size);
            Twin.this.draw(canvas, at, smooth);
            if (!points) return;
            close.part(frame);
            frame.set(frame.left * size, frame.top * size, frame.right * size, frame.bottom * size);
            float unit = getHeight() / 720f;
            frame.inset(unit, unit);
            line.setColor(0x66101820);
            line.setStrokeWidth(5 * unit);
            canvas.drawRoundRect(frame, 9 * unit, 9 * unit, line);
            line.setColor(0xff19c3d6);
            line.setStrokeWidth(3 * unit);
            canvas.drawRoundRect(frame, 9 * unit, 9 * unit, line);
            pointer.draw(canvas, pointerX * size, pointerY * size, 1);
        }
    }

    /** A part of the page, for a finger. */
    @SuppressLint("ViewConstructor")
    private final class Close extends View {
        private final Matrix at = new Matrix();
        private final Paint smooth = new Paint(Paint.FILTER_BITMAP_FLAG);
        private final Pointer pointer;
        private final GestureDetector hand;
        private final ScaleGestureDetector pinch;
        /** Its middle on the hidden screen, and its own pixels for each one there. */
        private float x = width / 2f, y = height / 2f, size = USUAL;
        /** Pixels of the hidden screen in a second. */
        private float speedX, speedY;
        private long moved, pressed;
        private boolean glides;

        Close(Context context, float round) {
            super(context);
            pointer = new Pointer(Pointer.unit(context));
            setBackgroundColor(Color.WHITE);
            setAlpha(0);
            setVisibility(INVISIBLE);
            setContentDescription("Close-up of the page");
            setClipToOutline(true);
            setOutlineProvider(new ViewOutlineProvider() {
                @Override public void getOutline(View view, Outline outline) {
                    outline.setRoundRect(0, 0, view.getWidth(), view.getHeight(), round);
                }
            });
            hand = new GestureDetector(context, new GestureDetector.SimpleOnGestureListener() {
                @Override public boolean onDown(MotionEvent event) { return true; }

                @Override public boolean onScroll(MotionEvent from, MotionEvent to, float dx, float dy) {
                    if (!pinch.isInProgress()) go(dx / size, dy / size);
                    return true;
                }

                @Override public boolean onSingleTapUp(MotionEvent event) {
                    finger.tap(left() + event.getX() / size, top() + event.getY() / size);
                    return true;
                }

                @Override public boolean onFling(MotionEvent from, MotionEvent to, float vx, float vy) {
                    speedX = -vx / size;
                    speedY = -vy / size;
                    glide();
                    return true;
                }
            }, main);
            hand.setIsLongpressEnabled(false);
            pinch = new ScaleGestureDetector(context, new ScaleGestureDetector.SimpleOnScaleGestureListener() {
                @Override public boolean onScale(ScaleGestureDetector two) {
                    // What is between the fingers stays there.
                    float dx = two.getFocusX() - getWidth() / 2f, dy = two.getFocusY() - getHeight() / 2f;
                    float before = size;
                    size = Math.max(smallest(), Math.min(LARGEST, size * two.getScaleFactor()));
                    x += dx / before - dx / size;
                    y += dy / before - dy / size;
                    stay();
                    redraw();
                    return true;
                }
            }, main);
            pinch.setQuickScaleEnabled(false);
        }

        /** The whole page is as wide or as high as the close-up. */
        private float smallest() { return Math.max(getWidth() / (float) width, getHeight() / (float) height); }
        private float left() { return x - getWidth() / 2f / size; }
        private float top() { return y - getHeight() / 2f / size; }

        void part(RectF into) {
            into.set(left(), top(), left() + getWidth() / size, top() + getHeight() / size);
        }

        private void stay() {
            float halfWide = getWidth() / 2f / size, halfHigh = getHeight() / 2f / size;
            x = Math.max(halfWide, Math.min(width - halfWide, x));
            y = Math.max(halfHigh, Math.min(height - halfHigh, y));
        }

        /** Moves the close-up, and the page itself when there is no more of it that way. */
        private void go(float dx, float dy) {
            float wanted = y + dy;
            x += dx;
            y = wanted;
            stay();
            if (wanted != y) finger.push(x, y, wanted - y);
            redraw();
        }

        /** Keeps the pointer in the inner part. */
        void follow(float px, float py) {
            if (getWidth() == 0) return;
            float wide = 0.3f * getWidth() / size, high = 0.3f * getHeight() / size;
            x = Math.max(px - wide, Math.min(px + wide, x));
            y = Math.max(py - high, Math.min(py + high, y));
            stay();
        }

        void press() {
            pressed = System.nanoTime();
            redraw();
        }

        void halt() {
            speedX = speedY = 0;
        }

        private void glide() {
            moved = System.nanoTime();
            if (glides) return;
            glides = true;
            postOnAnimation(this::slide);
        }

        private void slide() {
            long now = System.nanoTime();
            double time = Math.min(0.05, (now - moved) / 1e9);
            moved = now;
            go((float) (speedX * time), (float) (speedY * time));
            float left = (float) Math.pow(GLIDES, time);
            speedX *= left;
            speedY *= left;
            glides = Math.hypot(speedX, speedY) * size > 24 && isAttachedToWindow();
            if (glides) postOnAnimation(this::slide);
        }

        @SuppressLint("ClickableViewAccessibility")
        @Override public boolean onTouchEvent(MotionEvent event) {
            if (!points) return true;
            if (event.getActionMasked() == MotionEvent.ACTION_DOWN) {
                halt();
                finger.down();
            }
            pinch.onTouchEvent(event);
            hand.onTouchEvent(event);
            return true;
        }

        @Override protected void onSizeChanged(int wide, int high, int oldWide, int oldHigh) { stay(); }

        @Override protected void onDraw(Canvas canvas) {
            at.setScale(size, size);
            at.postTranslate(-left() * size, -top() * size);
            Twin.this.draw(canvas, at, smooth);
            // It gets smaller for a moment when something is pressed.
            float since = (System.nanoTime() - pressed) / 1e9f;
            float down = since < 0.2f ? 1 - 0.2f * (float) Math.sin(Math.PI * since / 0.2f) : 1;
            pointer.draw(canvas, (pointerX - left()) * size, (pointerY - top()) * size, down);
            if (down < 1) postInvalidateOnAnimation();
        }
    }
}

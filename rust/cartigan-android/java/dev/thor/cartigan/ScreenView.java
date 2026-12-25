package dev.thor.cartigan;

import android.annotation.SuppressLint;
import android.content.Context;
import android.opengl.GLSurfaceView;
import android.os.Process;
import android.util.Log;
import android.view.MotionEvent;
import javax.microedition.khronos.egl.EGL10;
import javax.microedition.khronos.egl.EGLConfig;
import javax.microedition.khronos.egl.EGLDisplay;
import javax.microedition.khronos.opengles.GL10;

/** One screen of Cartigan. It draws only when something changed or moves. */
@SuppressLint("ViewConstructor")
final class ScreenView extends GLSurfaceView implements GLSurfaceView.Renderer {
    /** What the views need from the activity. */
    interface Host {
        /** After a frame or a touch. Any thread. */
        void settled(ScreenView from);
    }

    final int screen;
    private final Host host;
    private volatile long drawn = -1;
    /** What the surface is made for, and what was last asked for. */
    private int fine = 1;
    private volatile int wanted = 1;
    private final Runnable render = this::requestRender;

    ScreenView(Context context, int screen, Host host) {
        super(context);
        this.screen = screen;
        this.host = host;
        setEGLContextClientVersion(3);
        // Coming back from a game shows the first frame right away.
        setPreserveEGLContextOnPause(true);
        // For the edges of what is in 3D: both screens show the character.
        setEGLConfigChooser(new Chooser(4));
        setRenderer(this);
        setRenderMode(RENDERMODE_WHEN_DIRTY);
        setContentDescription(screen == 0 ? "Cartigan, selected game" : "Cartigan, collection");
        setFocusable(false);
        wanted = Native.fineness();
    }

    @Override protected void onSizeChanged(int width, int height, int oldWidth, int oldHeight) {
        super.onSizeChanged(width, height, oldWidth, oldHeight);
        fine = 1;
        refine();
    }

    /** Draws more pixels than the screen has, and the display hardware joins them. */
    private void refine() {
        int next = wanted;
        if (next == fine || getWidth() == 0 || getHeight() == 0) return;
        fine = next;
        if (next > 1) getHolder().setFixedSize(getWidth() * next, getHeight() * next);
        else getHolder().setSizeFromLayout();
    }

    @Override public void onSurfaceCreated(GL10 gl, EGLConfig config) {
        try {
            Process.setThreadPriority(Process.THREAD_PRIORITY_DISPLAY);
        } catch (SecurityException kept) {
            // The usual priority still works.
        }
        String problem = Native.surfaceCreated(screen);
        if (problem != null) Log.e("Cartigan", "Screen " + screen + " can't draw: " + problem);
    }

    @Override public void onSurfaceChanged(GL10 gl, int width, int height) {
        Native.surfaceChanged(screen, width, height, Displays.pace(getHolder().getSurface(), getDisplay()));
    }

    @Override public void onDrawFrame(GL10 gl) {
        drawn = Native.revision();
        double next = Native.draw(screen, Native.now());
        removeCallbacks(render);
        if (next == 0) requestRender();
        else if (next > 0) postDelayed(render, (long) Math.ceil(next * 1000));
        host.settled(this);
    }

    void follow(long revision, int fineness) {
        if (wanted != fineness) {
            wanted = fineness;
            post(this::refine);
        }
        if (drawn != revision) requestRender();
    }

    @SuppressLint("ClickableViewAccessibility")
    @Override public boolean onTouchEvent(MotionEvent event) {
        int phase = switch (event.getActionMasked()) {
            case MotionEvent.ACTION_DOWN -> 0;
            case MotionEvent.ACTION_MOVE -> 1;
            case MotionEvent.ACTION_UP -> 2;
            case MotionEvent.ACTION_CANCEL, MotionEvent.ACTION_POINTER_DOWN -> 3;
            default -> -1;
        };
        if (phase < 0) return true;
        // In pixels of what is drawn.
        android.graphics.Rect drawn = getHolder().getSurfaceFrame();
        float x = event.getX() * drawn.width() / Math.max(1, getWidth());
        float y = event.getY() * drawn.height() / Math.max(1, getHeight());
        Native.touch(screen, phase, x, y, Native.now());
        host.settled(this);
        return true;
    }

    private static final class Chooser implements EGLConfigChooser {
        private static final int OPENGL_ES3 = 0x40;
        private final int samples;
        Chooser(int samples) { this.samples = samples; }

        @Override public EGLConfig chooseConfig(EGL10 egl, EGLDisplay display) {
            // The formats with the least depth come first, and 16 bits are too few to keep the thin
            // layers of a box apart. So ask for 24.
            for (int[] format : new int[][] {{samples, 24}, {0, 24}, {samples, 16}, {0, 16}}) {
                int count = format[0];
                int[] wanted = {EGL10.EGL_RED_SIZE, 8, EGL10.EGL_GREEN_SIZE, 8, EGL10.EGL_BLUE_SIZE, 8,
                        EGL10.EGL_DEPTH_SIZE, format[1], EGL10.EGL_RENDERABLE_TYPE, OPENGL_ES3,
                        EGL10.EGL_SAMPLE_BUFFERS, count > 0 ? 1 : 0, EGL10.EGL_SAMPLES, count, EGL10.EGL_NONE};
                EGLConfig[] found = new EGLConfig[1];
                int[] number = new int[1];
                if (egl.eglChooseConfig(display, wanted, found, 1, number) && number[0] > 0) return found[0];
            }
            throw new IllegalStateException("No OpenGL ES 3 screen format");
        }
    }
}

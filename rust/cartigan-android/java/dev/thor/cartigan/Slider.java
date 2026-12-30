package dev.thor.cartigan;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.RectF;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/**
 * Cartigan's slider for what stands on top of other apps, as `slider` in mixer.rs: a deep groove, a
 * filled part and a white knob. They are drawn once, on any thread, and then only moved.
 */
final class Slider {
    /** Empty pixels around a piece. */
    private static final int ROOM = 2;
    private static final float KNOB = 20, NEAR = 23;

    /** Seconds on the clock of the screen's pictures. */
    static double now() { return SystemClock.uptimeMillis() / 1000.0; }

    private static final ExecutorService work = Executors.newSingleThreadExecutor();
    private static final Handler main = new Handler(Looper.getMainLooper());
    /** The one of the quick menu, and what it was made for. Main thread. */
    private static Slider last;
    private static String made = "";

    /** The one for this look and size, or null until it is made. Then `then` runs. */
    static Slider of(Look look, float c, float wide, float high, Runnable then) {
        String wanted = look.stamp + " " + c + " " + wide;
        if (wanted.equals(made)) return last;
        made = wanted;
        last = null;
        work.execute(() -> {
            Slider ready = new Slider(look, c, wide, high);
            main.post(() -> {
                if (!wanted.equals(made)) return;
                last = ready;
                then.run();
            });
        });
        return null;
    }

    private final Look look;
    private final float wide, high, c;
    private final Bitmap groove, full, knob, near;
    private final int margin;
    private final RectF part = new RectF();

    /** For a track of this size in pixels. `c` are the pixels in a unit. */
    Slider(Look look, float c, float wide, float high) {
        this.look = look;
        this.c = c;
        this.wide = wide;
        this.high = high;
        int w = (int) Math.ceil(wide) + 2 * ROOM, h = (int) Math.ceil(high) + 2 * ROOM;
        int empty = Shapes.blend(look.edge, look.panel, 0.4f), color = look.accent;
        Shapes shapes = new Shapes(look, c, w, h);
        shapes.gradient(ROOM, ROOM, wide, high, high / 2, Shapes.blend(empty, look.ink, 0.13f), empty);
        groove = shapes.picture();
        shapes = new Shapes(look, c, w, h);
        boolean paper = look.outfit.equals("Papercraft");
        shapes.gradient(ROOM, ROOM, wide, high, high / 2, paper ? color : Shapes.blend(color, Color.WHITE, 0.2f), color);
        // The light runs along it, but only where it is thick enough to show.
        if (high > 5 * c && !paper) shapes.fill(ROOM + 0.42f * high, ROOM + 0.18f * high, wide - 0.84f * high, 0.2f * high, 0.1f * high, 0x4dffffff);
        full = shapes.picture();
        margin = (int) Math.ceil(5 * c);
        knob = knob(KNOB * c, look.edge);
        near = knob(NEAR * c, look.accent);
    }

    private Bitmap knob(float side, int dot) {
        // An even number, so that its middle is one.
        int all = 2 * ((int) Math.ceil(side / 2) + margin);
        float at = (all - side) / 2, in = 0.32f * side;
        Shapes shapes = new Shapes(look, c, all, all);
        shapes.soft(at, at + 1.8f * c, side, side, side / 2, 3 * c, Color.BLACK, 0.3f);
        shapes.gradient(at, at, side, side, side / 2, Color.WHITE, Shapes.blend(Color.WHITE, Shapes.SHADOW, 0.1f));
        shapes.stroke(at, at, side, side, side / 2, 0.9f * c, look.edge);
        shapes.fill(at + in, at + in, side - 2 * in, side - 2 * in, side, dot);
        return shapes.picture();
    }

    /** `share` is how full it is, and `kick` how much it still shows a press. */
    void draw(Canvas canvas, float left, float top, float share, float kick, boolean chosen) {
        Paint paint = look.paint;
        paint.setColor(Color.BLACK);
        canvas.drawBitmap(groove, left - ROOM, top - ROOM, paint);
        float round = high / 2, x = left + round + (wide - high) * share, y = top + round;
        if (share > 0) {
            // Its end is below the knob.
            int depth = canvas.save();
            canvas.clipRect(left - ROOM, top - ROOM, x, top + high + ROOM);
            canvas.drawBitmap(full, left - ROOM, top - ROOM, paint);
            canvas.restoreToCount(depth);
        }
        Bitmap own = chosen ? near : knob;
        float side = (chosen ? NEAR : KNOB) + 4 * kick, half = own.getWidth() / 2f * side / (chosen ? NEAR : KNOB);
        if (kick > 0) {
            float glow = (side + 9 * kick) * c / 2;
            part.set(x - glow, y - glow, x + glow, y + glow);
            pill(canvas, part, Shapes.clear(look.accent, 0.26f * kick));
        }
        part.set(x - half, y - half, x + half, y + half);
        paint.setColor(Color.BLACK);
        canvas.drawBitmap(own, null, part, paint);
    }

    /** Something as round as the theme allows. */
    private void pill(Canvas canvas, RectF rect, int color) {
        float round = rect.height() / 2 * (look.outfit.equals("Papercraft") ? 0.3f : look.bend);
        look.paint.setColor(color);
        canvas.drawRoundRect(rect, round, round, look.paint);
    }

    /** The picture beside it. A speaker sends out a wave when it gets louder or quieter. */
    void sign(Canvas canvas, String name, boolean wave, float x, float y, float side, float kick) {
        if (wave && kick > 0) {
            float line = 0.086f * side, half = side / 2 * (1 + 0.75f * (1 - kick)) - line / 2;
            part.set(x - half, y - half, x + half, y + half);
            look.paint.setStyle(Paint.Style.STROKE);
            look.paint.setStrokeWidth(line);
            pill(canvas, part, Shapes.clear(look.ink, 0.3f * kick));
            look.paint.setStyle(Paint.Style.FILL);
        }
        look.icon(canvas, name, x, y, side * (1 + 0.16f * kick), look.ink);
    }
}

package dev.thor.cartigan;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Path;

/** A round white hand-made arrow that shows on every page. */
final class Pointer {
    private final Path arrow = new Path();
    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final float unit;

    Pointer(float unit) {
        this.unit = unit;
        arrow.lineTo(7 * unit, 26 * unit);
        arrow.lineTo(13 * unit, 15 * unit);
        arrow.lineTo(25 * unit, 11 * unit);
        arrow.close();
        paint.setStrokeJoin(Paint.Join.ROUND);
        paint.setStrokeCap(Paint.Cap.ROUND);
    }

    static float unit(Context context) { return Math.max(1, context.getResources().getDisplayMetrics().heightPixels / 720f); }

    /** Its tip is at `x` and `y`. */
    void draw(Canvas canvas, float x, float y, float size) {
        canvas.save();
        canvas.translate(x, y);
        canvas.scale(size, size);
        paint.setStyle(Paint.Style.FILL_AND_STROKE);
        paint.setStrokeWidth(7.8f * unit);
        paint.setColor(0xff1b2430);
        canvas.drawPath(arrow, paint);
        paint.setStrokeWidth(3 * unit);
        paint.setColor(Color.WHITE);
        canvas.drawPath(arrow, paint);
        canvas.restore();
    }
}

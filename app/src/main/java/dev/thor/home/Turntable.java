package dev.thor.home;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Matrix;
import android.graphics.Paint;

/** The moving layer contains one solid object. Text and full-bleed artwork stay independent. */
final class Turntable {
    private static final float FOCAL = 720, HALF_DEPTH = 6;
    private static final long CYCLE = 18_000;
    private static final double MAX_YAW = .235; // radians, matching the companion preview
    private final Matrix transform = new Matrix();
    private final float[] values = {1,0,0, 0,1,0, 0,0,1};
    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private float sine, cosine, lift, bank, width, height, distance;

    private void position(long elapsed, Bitmap art, boolean gallery) {
        // Keep the cover readable at every phase, including when the display
        // freezes at the five-second dim or at a title-specific timeout.
        double phase = 2 * Math.PI * (elapsed % CYCLE) / CYCLE;
        double yaw = MAX_YAW * Math.sin(phase);
        sine = (float) Math.sin(yaw);
        cosine = (float) Math.cos(yaw);
        if (gallery) {
            lift = 2f * (1 - (float) Math.cos(phase));
            bank = 0;
            float scale = Math.min(366f / art.getWidth(), 161f / art.getHeight());
            width = art.getWidth() * scale;
            height = art.getHeight() * scale;
        } else {
            // Three rises and two gentle rolls per turn. Every axis shares
            // the same clock, so pausing on dim holds the entire pose.
            lift = 2.4f * (1 - (float) Math.cos(3 * phase));
            bank = 1.4f * (float) Math.sin(2 * phase);
            width = 144;
            height = 149;
        }
        // A smooth upper bound on near-edge travel avoids a scale kink as the
        // cover passes straight through center.
        distance = FOCAL + HALF_DEPTH + width * .5f * (float) Math.sqrt(sine*sine + .0004f);
    }

    private void shadow(Canvas c, boolean dark) {
        // Keep the contact shadow on the ground as the shell rises.
        float radius = 53 - 2 * lift;
        paint.setColor(dark ? 0x24051022 : 0x12112842);
        c.drawOval(-radius, 79, radius, 87, paint);
        radius *= .72f;
        paint.setColor(dark ? 0x30051022 : 0x1a112842);
        c.drawOval(-radius, 80.5f, radius, 85.5f, paint);
    }

    // Homogeneous projection for a vertical plane with x' = a*x+b, z' = u*x+v.
    // Recede by the near edge's travel to keep it out of the clock and title.
    private void project(Canvas canvas, float a, float b, float u, float v) {
        values[0] = a;
        values[2] = b;
        values[6] = -u / FOCAL;
        values[8] = (distance - v) / FOCAL;
        transform.setValues(values);
        canvas.concat(transform);
    }

    void draw(Canvas c, CompanionArt art, Bitmap cover, int accent, boolean dark,
              boolean gallery, long elapsed) {
        gallery &= cover != null;
        position(elapsed, cover, gallery);
        c.save();
        if (!gallery) shadow(c, dark);
        c.translate(0, -lift);
        if (!gallery) c.rotate(bank);
        // Cull the side while perspective puts it behind the front.
        if (Math.abs(sine) * distance > width / 2) {
            float edge = Math.copySign(width / 2, -sine);
            c.save();
            project(c, sine, cosine * edge, cosine, -sine * edge);
            float half = Math.max(1, height / 2 - (gallery ? 0 : 4));
            paint.setColor(dark ? 0xff263f52 : 0xff91aab7);
            c.drawRoundRect(-HALF_DEPTH, -half, HALF_DEPTH, half, 1, 1, paint);
            paint.setColor(0x75ffffff);
            c.drawRect(-4, -half, -3, half, paint);
            if (!gallery) {
                // Reuse the same projected plane and Paint across every frame.
                paint.setColor(0x63142743);
                c.drawRect(-.7f, -half, .7f, half, paint);
                c.drawRoundRect(-4, half-31, 4, half-13, 1.5f, 1.5f, paint);
                for (int i=0; i<6; ++i) {
                    float y = 17 + i*4 - half;
                    c.drawRect(-4, y, 4, y+1.3f, paint);
                }
                paint.setColor(0x88ffffff);
                for (int i=0; i<6; ++i) {
                    float y = 18.3f + i*4 - half;
                    c.drawRect(-4, y, 4, y+.85f, paint);
                }
            }
            c.restore();
        }
        project(c, cosine, sine * HALF_DEPTH, -sine, cosine * HALF_DEPTH);
        c.translate(-212, gallery ? -126 : -127);
        art.object(c, cover, accent, dark, gallery, false);
        if (!gallery) art.glint(c, sine);
        c.restore();
    }
}

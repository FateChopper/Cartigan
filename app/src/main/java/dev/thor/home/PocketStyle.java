package dev.thor.home;

import android.content.Context;
import android.content.res.Resources;
import android.graphics.*;
import android.graphics.drawable.*;

/** Native surfaces for the launcher and its renderer-independent recovery screen. */
final class PocketStyle {
    private PocketStyle() {}
    static final int BG = 0xffe4f6f4, PANEL = 0xfffaffff;
    static final int INK = 0xff17364a, TEXT = INK, MUTED = 0xff425e70;
    static final int ACCENT = 0xff00715f, ON_ACCENT = 0xffffffff;

    static Drawable background() { return new Pearl(); }
    static Drawable tile(Context context) { return control(context.getResources(), false); }
    static Drawable button(Context context) { return control(context.getResources(), true); }
    static Drawable button() { return control(Resources.getSystem(), true); }

    // Raised opaque keycaps. Selection, pointer hover and press use different
    // edge colors and widths without a layout shift or an animated ripple.
    private static Drawable control(Resources res, boolean pill) {
        float dp = res.getDisplayMetrics().density;
        float radius = pill ? 1000 * dp : 19 * dp;
        StateListDrawable states = new StateListDrawable();
        states.addState(new int[]{android.R.attr.state_pressed},
                cap(dp, radius, 4, INK, 0xffa6e8de, 0xffd9fff3, true));
        for (int attr : new int[]{android.R.attr.state_focused, android.R.attr.state_selected}) {
            states.addState(new int[]{attr},
                    cap(dp, radius, 4, ACCENT, PANEL, 0xffaef9df, false));
        }
        states.addState(new int[]{android.R.attr.state_hovered},
                cap(dp, radius, 3, 0xff165e8c, PANEL, 0xffc6eaff, false));
        states.addState(new int[0], cap(dp, radius, 1, 0xff8fb5be,
                Color.WHITE, pill ? 0xffd4f4ed : 0xffeaf4f7, false));
        return states;
    }

    private static Drawable cap(float dp, float radius, int width, int edge,
                                int top, int bottom, boolean down) {
        int gap = Math.max(1, Math.round(width * dp));
        int rise = down ? 0 : Math.max(1, Math.round(2 * dp));
        GradientDrawable frame = new GradientDrawable();
        frame.setCornerRadius(radius);
        frame.setColor(edge);
        GradientDrawable face = new GradientDrawable(GradientDrawable.Orientation.TOP_BOTTOM,
                new int[]{top, bottom});
        face.setCornerRadius(Math.max(0, radius - gap));
        face.setStroke(Math.max(1, Math.round(dp)), Color.WHITE);
        LayerDrawable layers = new LayerDrawable(new Drawable[]{frame, face});
        layers.setLayerInset(1, gap, gap, gap, gap + rise);
        return layers;
    }

    /** Native Pearl Plaza. Wide and compact compositions match the two Home
     * canvases. Paths are rebuilt only on resize or a density change. */
    static final class Pearl extends Drawable {
        private final Paint brush = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Path water = new Path(), mint = new Path(), threads = new Path();
        private final Path pieces = new Path(), shine = new Path();
        private final Matrix pose = new Matrix();
        private final Path shape = new Path();
        private LinearGradient glaze;
        private float[] dots;
        private float unit;
        private int alpha = 255;

        private int density = 2, index;
        private float shift, bob, tide;

        void density(int count) {
            if (density == count) return;
            density = count;
            onBoundsChange(getBounds());
            invalidateSelf();
        }

        void phase(double angle) {
            shift = (float)Math.sin(angle) * 21;
            bob = (float)Math.sin(2 * angle) * 30;
            tide = (float)(1 - Math.cos(angle)) * 15;
            invalidateSelf();
        }

        private void piece(float x, float y, float size, float angle) {
            if (density == 0 || (density == 1 && (index++ & 1) != 0)) return;
            float r = size / 2;
            pose.setRotate(angle);
            pose.postTranslate(x, y);
            shape.rewind();
            shape.addRoundRect(-r, -r, r, r, r*.44f, r*.44f, Path.Direction.CW);
            pieces.addPath(shape, pose);
            shape.rewind();
            float q = .86f*r;
            shape.moveTo(-q, -.48f*r);
            shape.quadTo(-q, -q, -.48f*r, -q);
            shape.lineTo(.48f*r, -q);
            shape.quadTo(q, -q, q, -.48f*r);
            shape.lineTo(q, -.2f*r);
            shape.quadTo(-.1f*r, -.38f*r, -q, .34f*r);
            shape.close();
            shine.addPath(shape, pose);
        }

        @Override protected void onBoundsChange(Rect b) {
            float w = b.width(), h = b.height();
            if (w <= 0 || h <= 0) return;
            boolean compact = w < h * 1.43f;
            unit = Math.min(w,h) / 1080f;
            glaze = new LinearGradient(0, 0, 0, h, new int[]{
                    0xffdcecee, 0xfffbfdfd, 0xffe0f3f1}, null, Shader.TileMode.CLAMP);
            // Bound work even on a large TV or unusually wide split-screen.
            float pitch = Math.max(23*unit, Math.max(w,h)/84);
            int cols = Math.round(w/pitch), rows = Math.round(h/pitch);
            dots = new float[2*cols*rows];
            int p = 0;
            for (int j=0; j<rows; j++) for (int i=0; i<cols; i++) {
                dots[p++] = (i+.5f)*pitch;
                dots[p++] = (j+.5f)*pitch;
            }
            water.rewind();
            mint.rewind();
            threads.rewind();
            index = 0;
            pieces.rewind();
            shine.rewind();
            if (compact) {
                water.moveTo(0,.85f*h);
                water.cubicTo(.42f*w,.76f*h,.61f*w,1.12f*h,w,.87f*h);
                mint.moveTo(0,.8f*h);
                mint.cubicTo(.25f*w,h,.6f*w,1.01f*h,w,.73f*h);
                piece(.12f*w,.11f*h,61*unit,-16);
                piece(.18f*w,.055f*h,27*unit,13);
                piece(.86f*w,.85f*h,96*unit,20);
                piece(.77f*w,.915f*h,39*unit,-9);
            } else {
                water.moveTo(0,.52f*h);
                water.cubicTo(.33f*w,1.02f*h,.62f*w,.89f*h,w,.44f*h);
                mint.moveTo(0,.68f*h);
                mint.cubicTo(.33f*w,.52f*h,.59f*w,1.15f*h,w,.63f*h);
                piece(.055f*w,.49f*h,68*unit,18);
                piece(.127f*w,.32f*h,132*unit,-16);
                piece(.216f*w,.22f*h,44*unit,9);
                piece(.196f*w,.49f*h,62*unit,24);
                piece(.917f*w,.28f*h,74*unit,18);
                piece(.825f*w,.37f*h,43*unit,-21);
                piece(.877f*w,.53f*h,149*unit,15);
                piece(.78f*w,.58f*h,59*unit,-14);
            }
            for (int i=0; i<6; i++) {
                threads.moveTo(0,(compact ? .84f+i*.016f : .62f+i*.02f)*h);
                if (compact) threads.quadTo(.53f*w,(1.18f-i*.022f)*h,w,(.75f+i*.016f)*h);
                else threads.cubicTo(.29f*w,(1.04f-i*.019f)*h,.67f*w,
                        (.58f+i*.043f)*h,w,(.86f-i*.015f)*h);
            }
            threads.addPath(water);
            threads.addPath(mint);
            water.lineTo(w,h); water.lineTo(0,h); water.close();
            mint.lineTo(w,h); mint.lineTo(0,h); mint.close();
        }

        private void color(int value, int opacity) {
            brush.setColor(value);
            brush.setAlpha(alpha * opacity / 255);
        }
        @Override public void draw(Canvas c) {
            Rect b = getBounds();
            if (b.isEmpty()) return;
            int save = c.save();
            c.clipRect(b);
            c.translate(b.left,b.top);
            brush.setStyle(Paint.Style.FILL);
            brush.setShader(glaze);
            brush.setAlpha(alpha);
            c.drawRect(0,0,b.width(),b.height(),brush);
            brush.setShader(null);
            brush.setStrokeCap(Paint.Cap.ROUND);
            brush.setStrokeWidth(5.3f*unit);
            color(Color.WHITE,208);
            c.drawPoints(dots,brush);
            c.translate(0,-2.5f*unit);
            color(0xff58abbe,73);
            c.drawPoints(dots,brush);
            c.translate(0,2.5f*unit);
            int layer = c.save();
            c.translate(0, tide * unit);
            color(0xff65c9ed,43);
            c.drawPath(water,brush);
            color(0xff28d4b3,45);
            c.drawPath(mint,brush);
            color(Color.WHITE,170);
            brush.setStyle(Paint.Style.STROKE);
            brush.setStrokeWidth(Math.max(1,2.5f*unit));
            c.drawPath(threads,brush);
            c.restoreToCount(layer);
            c.translate(shift * unit, bob * unit);
            brush.setStyle(Paint.Style.FILL);
            color(0xffb8e8ef,137);
            c.drawPath(pieces,brush);
            color(Color.WHITE,170);
            c.drawPath(shine,brush);
            brush.setStyle(Paint.Style.STROKE);
            brush.setStrokeWidth(Math.max(1,2.5f*unit));
            c.drawPath(pieces,brush);
            c.restoreToCount(save);
        }
        @Override public void setAlpha(int value) { alpha = value; invalidateSelf(); }
        @Override public int getAlpha() { return alpha; }
        @Override public void setColorFilter(ColorFilter filter) {
            brush.setColorFilter(filter);
            invalidateSelf();
        }
        @Override public int getOpacity() { return PixelFormat.TRANSLUCENT; }
    }
}

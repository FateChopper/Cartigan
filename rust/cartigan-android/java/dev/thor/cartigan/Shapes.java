package dev.thor.cartigan;

import android.graphics.Bitmap;

/**
 * The shapes of paint.rs and outfit.rs, drawn without a graphics chip into a picture. The formulas are
 * those of the shaders in cartigan-gl, so glass and paper look on top of a game as they do in Cartigan.
 * It takes some milliseconds, so it is only for what is drawn once and then moved.
 */
final class Shapes {
    private static final int FILL = 0, STROKE = 3, GLASS = 9, SHEET = 10;
    static final int SHADOW = 0xff0b4a50, DUSK = 0xff2a1c33;

    private final int wide, high;
    /** Red, green, blue and cover of each pixel, the colors times the cover. */
    private final float[] all;
    private final Look look;
    /** Pixels in a unit, for the thickness of paper. */
    private final float unit;
    private final boolean paper;

    Shapes(Look look, float unit, int wide, int high) {
        this.look = look;
        this.unit = unit;
        this.wide = wide;
        this.high = high;
        paper = look.outfit.equals("Papercraft");
        all = new float[4 * wide * high];
    }

    Bitmap picture() {
        int[] colors = new int[wide * high];
        for (int at = 0; at < colors.length; at++) {
            float cover = all[4 * at + 3];
            int color = Math.round(255 * cover) << 24;
            // A bitmap takes them without the cover, and puts it in again.
            if (cover > 0) for (int part = 0; part < 3; part++) color |= Math.round(255 * clamp(all[4 * at + part] / cover, 0, 1)) << 16 - 8 * part;
            colors[at] = color;
        }
        return Bitmap.createBitmap(colors, wide, high, Bitmap.Config.ARGB_8888);
    }

    // As in paint.rs ----------------------------------------------------------------------------

    void fill(float x, float y, float w, float h, float round, int color) {
        gradient(x, y, w, h, round, color, color);
    }

    void gradient(float x, float y, float w, float h, float round, int top, int low) {
        float corner = round * bend();
        // What has corners is a thing, and those are flat in most outfits.
        boolean flat = !look.plain && !look.outfit.equals("Nightdrive") && corner > 0;
        push(x, y, w, h, top, flat ? blend(top, low, 0.5f) : low, corner, 0, FILL);
    }

    void soft(float x, float y, float w, float h, float round, float blur, int color, float seen) {
        push(x, y, w, h, clear(color, seen * haze()), clear(color, seen * haze()), round * bend(), blur, FILL);
    }

    void stroke(float x, float y, float w, float h, float round, float line, int color) {
        push(x, y, w, h, color, color, round * bend(), line, STROKE);
    }

    /** As `glass` in hub.rs, for something that isn't pressed. */
    void glass(float u, float x, float y, float w, float h, float round, int color) {
        if (paper) {
            soft(x + 0.5f * u, y + 2.6f * u, w, h, round, 2.8f * u, DUSK, 0.34f);
            plate(x, y + 1.5f * u, w, h, round, blend(color, DUSK, 0.26f));
            plate(x, y, w, h, round, color);
            return;
        }
        if (!look.plain) {
            plate(x, y, w, h, round, color);
            return;
        }
        soft(x, y + 1.7f * u, w, h, round, 4 * u, blend(SHADOW, color, 0.4f), 0.3f);
        plate(x, y, w, h, round, color);
        // White glass on a white page needs a line to stand out.
        if (light(color) > 0.7f) stroke(x, y, w, h, round, 0.8f * u, clear(SHADOW, 0.2f));
    }

    /** As `plate` in outfit.rs. */
    private void plate(float x, float y, float w, float h, float round, int color) {
        float line = clamp(Math.min(w, h) / 28, 1, 3.5f);
        int ink = look.ink;
        switch (look.outfit) {
            case "Classic", "Papercraft" -> push(x, y, w, h, color, color, round * bend(), 1, GLASS);
            case "Nightdrive" -> {
                int glow = blend(color, look.accent, 0.6f);
                soft(x - line, y - line, w + 2 * line, h + 2 * line, round, 7 * line, glow, 0.5f);
                fill(x, y, w, h, round, color);
                stroke(x, y, w, h, round, 1.6f * line, glow);
            }
            case "Pixel" -> {
                // Steps in place of corners: two bars that cross.
                float step = 2 * line;
                fill(x + step, y, w - 2 * step, h, 0, ink);
                fill(x, y + step, w, h - 2 * step, 0, ink);
                fill(x + step, y + step, w - 2 * step, h - 2 * step, 0, color);
                fill(x + step, y + step, w - 2 * step, step, 0, 0x80ffffff);
                fill(x + step, y + h - 2 * step, w - 2 * step, step, 0, 0x38000000);
            }
            case "Notebook" -> {
                fill(x, y, w, h, round, color);
                // Drawn twice, and never quite the same.
                stroke(x, y, w, h, round, 1.3f * line, ink);
                stroke(x + line, y - line, w - line, h + 1.6f * line, 1.3f * round, 0.8f * line, clear(ink, 0.55f));
            }
            case "Terminal" -> {
                fill(x, y, w, h, 0, color);
                stroke(x, y, w, h, 0, 1.2f * line, clear(look.accent, 0.8f));
            }
            case "Pop" -> {
                fill(x + 2.6f * line, y + 2.6f * line, w, h, round, ink);
                fill(x, y, w, h, round, color);
                stroke(x, y, w, h, round, 2.4f * line, ink);
            }
            default -> {
                fill(x, y, w, h, 0, color);
                stroke(x, y, w, h, 0, 0.9f * line, ink);
            }
        }
    }

    /** As `bend` in outfit.rs. Paper finds its corners by itself, see {@link #push}. */
    private float bend() { return paper ? 1 : look.bend; }

    /** How much of soft shadows there is. */
    private float haze() {
        return switch (look.outfit) {
            case "Terminal" -> 0.35f;
            case "Gallery" -> 0.5f;
            case "Pixel", "Notebook", "Pop" -> 0;
            default -> 1;
        };
    }

    /** As `fitted` and `push` in paint.rs. */
    private void push(float x, float y, float w, float h, int top, int low, float round, float soft, int kind) {
        float half = Math.min(w, h) / 2;
        if (paper && half >= 4 * unit) {
            // The rounder something is, the more it is cut down, so a pill becomes a strip.
            float strip = clamp((round / half - 0.5f) / 0.4f, 0, 1), cut = round * (0.5f - 0.2f * strip), thick = 1.1f * unit;
            boolean solid = top >>> 24 >= 247 && low >>> 24 >= 247;
            if (kind == GLASS || kind == FILL && soft == 0 && solid && half >= 5.5f * unit) {
                int color = blend(top, low, 0.5f);
                draw(x, y, w, h, color, color, cut, kind == GLASS ? thick : 0.6f * thick, SHEET);
                return;
            }
            if (kind != FILL || soft < 0.35f * half) {
                round = cut;
                // Paper casts a short, crisp shadow.
                if (kind == FILL && soft > 0 && light(top) < 0.1f) soft = Math.max(0.7f, 0.55f * soft);
            }
        }
        draw(x, y, w, h, top, low, round, soft, kind);
    }

    // As in the shaders -------------------------------------------------------------------------

    private void draw(float x, float y, float w, float h, int top, int low, float round, float soft, int kind) {
        if (w <= 0 || h <= 0 || top >>> 24 == 0 && low >>> 24 == 0) return;
        float grow = kind == FILL ? soft + 1 : 1, hw = w / 2, hh = h / 2, corner = Math.min(round, Math.min(hw, hh));
        int left = Math.max(0, (int) (x - grow)), right = Math.min(wide, (int) Math.ceil(x + w + grow));
        int up = Math.max(0, (int) (y - grow)), down = Math.min(high, (int) Math.ceil(y + h + grow));
        float[] own = new float[4], from = parts(top), to = parts(low);
        for (int row = up; row < down; row++) {
            float ly = row + 0.5f - y - hh, t = clamp(ly / hh * 0.5f + 0.5f, 0, 1);
            for (int column = left; column < right; column++) {
                float lx = column + 0.5f - x - hw;
                for (int part = 0; part < 4; part++) own[part] = from[part] + (to[part] - from[part]) * t;
                float cover;
                if (kind == SHEET) {
                    cover = sheet(own, lx, ly, hw, hh, corner, soft);
                } else {
                    float qx = Math.abs(lx) - hw + corner, qy = Math.abs(ly) - hh + corner, mx = Math.max(qx, 0), my = Math.max(qy, 0);
                    float d = (float) Math.sqrt(mx * mx + my * my) + Math.min(Math.max(qx, qy), 0) - corner;
                    if (kind == GLASS) {
                        if (d < 0.5f) glass(own, lx, ly, hw, hh, d, corner);
                        cover = clamp(0.5f - d, 0, 1);
                    } else if (kind == STROKE) {
                        cover = clamp(0.5f - Math.abs(d + soft * 0.5f) + soft * 0.5f, 0, 1);
                    } else if (soft > 0) {
                        cover = 1 - step(-soft, soft, d);
                        cover *= cover;
                    } else cover = clamp(0.5f - d, 0, 1);
                }
                float seen = own[3] * cover;
                if (seen <= 0) continue;
                int at = 4 * (row * wide + column);
                for (int part = 0; part < 3; part++) all[at + part] = own[part] * seen + all[at + part] * (1 - seen);
                all[at + 3] = seen + all[at + 3] * (1 - seen);
            }
        }
    }

    /** A long piece of glass, as `plate` there. `d` is how far inside its edge a place is, below 0. */
    private static void glass(float[] c, float x, float y, float hw, float hh, float d, float round) {
        float px = x / hw, py = y / hh, e = clamp(1 + d / round, 0, 1);
        float rim = (float) Math.pow(1 - Math.sqrt(Math.max(1 - e * e, 0)), 2.4);
        float sheen = step(0, 0.08f, 0.86f - e) * (1 - step(-0.86f, -0.3f, py));
        // The lamp and its echo, where the ends of the piece bend like a ball.
        float cx = hw - round, cy = hh - round, ax = (x + cx) / round + 0.46f, ay = (y + cy) / round + 0.54f;
        float bx = (0.78f * ax - 0.63f * ay) / 0.19f, by = (0.63f * ax + 0.78f * ay) / 0.07f;
        float ex = ((x - cx) / round - 0.52f) / 0.065f, ey = ((y - cy) / round - 0.56f) / 0.065f;
        float spark = 0.9f - 0.9f * step(0.7f, 1.3f, (float) Math.sqrt(bx * bx + by * by)) + 0.6f - 0.6f * step(0.5f, 1.4f, (float) Math.sqrt(ex * ex + ey * ey));
        float film = 0.12f * step(0.6f, 0.97f, e), gathers = 0.5f * Math.max(py, 0) * step(0.4f, 1, e);
        for (int part = 0; part < 3; part++) {
            float tint = c[part], pale = mix(tint, 1, 0.62f), v = mix(tint, pale, 0.05f - 0.09f * py);
            v = mix(v, pale, gathers);
            if (film > 0) v += (0.5f + 0.5f * (float) Math.cos(6.2832 * (new float[] {0, 0.33f, 0.67f}[part] + 1.5f * e + 0.35f * px - 0.3f * py)) - 0.4f) * film;
            v = mix(v, 1, rim * (0.6f - 0.12f * py));
            v = mix(v, mix(pale, 1, 0.4f), 0.3f * sheen);
            c[part] = clamp(mix(v, 1, spark), 0, 1);
        }
        c[3] = mix(c[3], 1, Math.max(Math.max(0.8f * rim, 0.3f * sheen), spark));
    }

    /** A sheet of paper that scissors cut, as `sheet` there. Returns how much of it covers the place. */
    private float sheet(float[] c, float x, float y, float hw, float hh, float round, float thick) {
        float d = cut(x, y, hw, hh, round, thick), size = Math.max(unit / 2.741f, 0.5f), ax = x + hw, ay = y + hh;
        if (d >= 0.5f) return 0;
        float dx = cut(x + 1, y, hw, hh, round, thick) - d + 1e-5f, dy = cut(x, y + 1, hw, hh, round, thick) - d + 1e-5f;
        float light = 0.3f * c[0] + 0.6f * c[1] + 0.1f * c[2];
        float fiber = cloth(ax / 1.4f / size + 7, ay / 4.6f / size + 7) + cloth(ay / 1.7f / size, ax / 5.3f / size) - 1;
        float pulp = cloth(ax / (64 * size), ay / (64 * size)) - 0.5f;
        float edge = clamp(1 + d / (1.6f * thick), 0, 1) * (0.89f * dy - 0.45f * dx) / (float) Math.sqrt(dx * dx + dy * dy);
        for (int part = 0; part < 3; part++) {
            float v = c[part] * (1 + (0.014f + 0.026f * (1 - light)) * fiber + 0.03f * pulp);
            c[part] = clamp(v + edge * (edge > 0 ? 0.22f : 0.1f) * mix(1, 0.5f, light), 0, 1);
        }
        return clamp(0.5f - d, 0, 1);
    }

    /** How far a place is from the edge of a sheet. Its corners are a few straight cuts, and no cut is quite straight. */
    private float cut(float x, float y, float hw, float hh, float round, float thick) {
        float qx = Math.abs(x) - hw + round, qy = Math.abs(y) - hh + round, mx = Math.max(qx, 0), my = Math.max(qy, 0);
        float around = Math.max(Math.max(mx, my), Math.max(0.9239f * mx + 0.3827f * my, 0.3827f * mx + 0.9239f * my));
        float size = 58 * Math.max(unit / 2.741f, 0.5f);
        return around + Math.min(Math.max(qx, qy), 0) - round + (cloth((x + hw) / size, (y + hh) / size) - 0.5f) * 0.9f * thick;
    }

    private static float dots(float x, float y) {
        float a = part(x * 0.1031f), b = part(y * 0.1030f), more = a * (b + 33.33f) + b * (a + 33.33f);
        a += more;
        b += more;
        return part((a + b) * a);
    }

    private static float cloth(float x, float y) {
        float ix = (float) Math.floor(x), iy = (float) Math.floor(y), fx = x - ix, fy = y - iy;
        fx = fx * fx * (3 - 2 * fx);
        fy = fy * fy * (3 - 2 * fy);
        return mix(mix(dots(ix, iy), dots(ix + 1, iy), fx), mix(dots(ix, iy + 1), dots(ix + 1, iy + 1), fx), fy);
    }

    private static float part(float value) { return value - (float) Math.floor(value); }

    static float clamp(float value, float least, float most) { return Math.max(least, Math.min(most, value)); }

    static float mix(float a, float b, float share) { return a + (b - a) * share; }

    private static float step(float from, float to, float value) {
        float t = clamp((value - from) / (to - from), 0, 1);
        return t * t * (3 - 2 * t);
    }

    // Colors ------------------------------------------------------------------------------------

    private static float[] parts(int color) {
        return new float[] {(color >> 16 & 255) / 255f, (color >> 8 & 255) / 255f, (color & 255) / 255f, (color >>> 24) / 255f};
    }

    /** A color with its cover on the way to another one. */
    static int blend(int a, int b, float share) {
        int mixed = 0;
        for (int at = 0; at < 32; at += 8) mixed |= Math.round(mix(a >>> at & 255, b >>> at & 255, share)) << at;
        return mixed;
    }

    /** Only this much of what there is of a color. */
    static int clear(int color, float seen) { return color & 0xffffff | Math.round((color >>> 24) * clamp(seen, 0, 1)) << 24; }

    /** How bright it is, as in theme.rs. */
    private static float light(int color) {
        float[] parts = parts(color);
        double[] shares = {0.2126, 0.7152, 0.0722};
        double sum = 0;
        for (int at = 0; at < 3; at++) sum += shares[at] * (parts[at] <= 0.04045f ? parts[at] / 12.92 : Math.pow((parts[at] + 0.055) / 1.055, 2.4));
        return (float) sum;
    }
}

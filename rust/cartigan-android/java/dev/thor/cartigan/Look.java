package dev.thor.cartigan;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.PorterDuff;
import android.graphics.PorterDuffColorFilter;
import android.graphics.RectF;
import android.graphics.Shader;
import android.graphics.Typeface;
import android.util.LongSparseArray;
import android.util.SparseArray;
import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.time.LocalTime;
import java.util.Collections;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Iterator;
import java.util.Map;
import java.util.Set;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * The colors, letters, shapes and icons of Cartigan for what Java draws on top of other apps. Cartigan
 * writes them into a file, see over.rs. Without it, these are the ones of theme.rs.
 */
final class Look {
    private static final Map<String, Typeface> faces = new HashMap<>();
    private static final Map<String, Bitmap> pictures = new HashMap<>();

    private static final int CURSOR = 0xff00c6da, DUSK = 0xff2a1c33;

    /** The line around what is chosen. */
    final int cursor;
    final int panel, row, ink, muted, accent, onAccent, edge, groove, disc;
    /** What is chosen, and the line around its light, as `chosen` and `rim` in theme.rs. */
    final int chosen, rim;
    /** QWERTY and the like, as in typing.rs. */
    final String letters;
    final boolean still, bright;
    /** Whether keys can be felt, and how strong, from 0 to 2. */
    final boolean felt;
    final int strength;
    /** How things are made, as in outfit.rs. The usual one is "Classic". */
    final String outfit;
    final boolean plain;
    /** How round corners are, and how large letters are, compared to the usual ones. */
    final float bend;
    private final float grow;
    /** The letters of a number that stands out, and how large those are. */
    private final Typeface strong;
    private final float swell;
    /** Icons that are letters of a font, as in papercraft.rs. */
    private final Map<String, String> signs = new HashMap<>();
    /** Whether Cartigan's volume slider shows in every app, but for these. See Rocker.java. */
    final boolean everywhere;
    final Set<String> apart = new HashSet<>();
    /** What keys of a color look like: the key and its letter while it is off, and both while it is on. */
    private final Map<Integer, int[]> keys = new HashMap<>();
    /** From the top of a page to its end, as on HOME. */
    final int sky, ground;
    final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.FILTER_BITMAP_FLAG);
    private final Context context;
    private final SparseArray<LongSparseArray<Shader>> shades = new SparseArray<>();
    private final RectF part = new RectF();
    private final SparseArray<PorterDuffColorFilter> tints = new SparseArray<>();

    /** Of the files that it comes from, see {@link #stamp}. */
    final long stamp;

    Look(Context context) {
        this.context = context;
        stamp = stamp(context);
        String text = "\"theme\":\"Light\"";
        try {
            text = new String(Files.readAllBytes(new File(context.getFilesDir(), "prefs.json").toPath()), StandardCharsets.UTF_8);
        } catch (IOException none) {
            // Nothing was ever changed.
        }
        letters = word(text, "letters", "Qwerty");
        still = text.contains("\"reducedMotion\":true");
        felt = !text.contains("\"haptics\":false");
        strength = switch (word(text, "rumble", "Medium")) { case "Light" -> 0; case "Strong" -> 2; default -> 1; };
        JSONObject file = over(context), own = worn(file);
        outfit = own == null ? "Classic" : file.optString("outfit", "Classic");
        plain = outfit.equals("Classic");
        bend = plain ? 1 : (float) file.optDouble("bend", 1);
        grow = plain ? 1 : (float) file.optDouble("grow", 1);
        String theme = word(text, "theme", "Light");
        bright = own == null ? theme.equals("Light") : own.optBoolean("bright", true);
        boolean black = theme.equals("Amoled");
        cursor = color(own, "cursor", CURSOR);
        panel = color(own, "panel", bright ? 0xfffcffff : black ? 0xff292d32 : 0xff172c47);
        row = color(own, "row", bright ? 0xfff4fbfb : black ? 0xff33383e : 0xff1f3753);
        ink = color(own, "ink", bright ? 0xff1c413e : black ? 0xfff6f9fb : 0xfff6ffff);
        muted = color(own, "muted", bright ? 0xff466561 : black ? 0xffbec7cb : 0xffbcd4ef);
        accent = color(own, "accent", bright ? 0xff006c62 : black ? 0xffa9e6de : 0xff62f6dc);
        onAccent = color(own, "onAccent", bright ? Color.WHITE : Color.BLACK);
        chosen = color(own, "chosen", mix(panel, cursor, bright ? 0.2f : 0.3f));
        rim = color(own, "rim", bright ? 0xff0095a4 : cursor);
        edge = color(own, "edge", bright ? 0xff8bc5bf : black ? 0xff63807f : 0xff39878a);
        groove = color(own, "groove", bright ? 0xffcfe6e2 : black ? 0xff454c53 : 0xff2b4c66);
        disc = color(own, "disc", groove);
        sky = color(own, "sky", bright ? 0xfffbfdfe : black ? Color.BLACK : 0xff17273f);
        ground = color(own, "ground", bright ? 0xffcfe5f6 : black ? 0xff0b1118 : 0xff0e2140);
        JSONObject known = own == null ? null : own.optJSONObject("keys");
        for (Iterator<String> names = known == null ? Collections.emptyIterator() : known.keys(); names.hasNext(); ) {
            String name = names.next();
            JSONArray four = known.optJSONArray(name);
            if (four == null || four.length() != 4) continue;
            int[] colors = new int[4];
            for (int i = 0; i < 4; i++) colors[i] = parse(four.optString(i), ink);
            keys.put(parse(name, 0), colors);
        }
        paint.setTypeface(face(context, plain ? "Title" : file.optString("font", "Title")));
        JSONObject volume = file.optJSONObject("volume");
        if (volume == null) volume = new JSONObject();
        everywhere = volume.optBoolean("everywhere", true);
        JSONArray others = volume.optJSONArray("apart");
        for (int i = 0; others != null && i < others.length(); i++) apart.add(others.optString(i));
        strong = plain ? face(context, "Title") : face(context, volume.optString("font", "Title"));
        swell = plain ? 1 : (float) volume.optDouble("grow", 1);
        JSONObject drawn = plain ? null : volume.optJSONObject("signs");
        for (Iterator<String> names = drawn == null ? Collections.emptyIterator() : drawn.keys(); names.hasNext(); ) {
            String name = names.next();
            signs.put(name, drawn.optString(name));
        }
    }

    /** Changes whenever Cartigan writes down another look, or its colors for the night begin. */
    static long stamp(Context context) {
        File file = new File(context.getFilesDir(), "over.json");
        int hour = LocalTime.now().getHour();
        return 31 * (31 * file.lastModified() + file.length()) + (hour >= 7 && hour < 19 ? 1 : 0);
    }

    private static Typeface face(Context context, String name) {
        return faces.computeIfAbsent(name, which -> {
            try {
                return Typeface.createFromAsset(context.getAssets(), which + ".ttf");
            } catch (RuntimeException missing) {
                return Typeface.DEFAULT_BOLD;
            }
        });
    }

    private static JSONObject over(Context context) {
        try {
            return new JSONObject(new String(Files.readAllBytes(new File(context.getFilesDir(), "over.json").toPath()), StandardCharsets.UTF_8));
        } catch (IOException | JSONException none) {
            return new JSONObject();
        }
    }

    /** The colors of this hour. The day is the same as in dress.rs. */
    private static JSONObject worn(JSONObject file) {
        int hour = LocalTime.now().getHour();
        JSONObject night = hour >= 7 && hour < 19 ? null : file.optJSONObject("night");
        return night == null ? file.optJSONObject("day") : night;
    }

    private static int color(JSONObject from, String name, int usual) {
        return from == null ? usual : parse(from.optString(name), usual);
    }

    private static int parse(String color, int usual) {
        try {
            return Color.parseColor(color);
        } catch (RuntimeException broken) {
            return usual;
        }
    }

    private static String word(String text, String name, String other) {
        String mark = "\"" + name + "\":\"";
        int from = text.indexOf(mark) + mark.length(), to = text.indexOf('"', from);
        return from < mark.length() || to < 0 ? other : text.substring(from, to);
    }

    static int mix(int a, int b, float share) {
        float t = Math.max(0, Math.min(1, share));
        return Color.rgb(Math.round(Color.red(a) + (Color.red(b) - Color.red(a)) * t), Math.round(Color.green(a) + (Color.green(b) - Color.green(a)) * t),
                Math.round(Color.blue(a) + (Color.blue(b) - Color.blue(a)) * t));
    }

    void fill(Canvas canvas, RectF rect, float round, int color) {
        paint.setColor(color);
        canvas.drawRoundRect(rect, round * bend, round * bend, paint);
    }

    /** Something chosen: tinted glass in the light that marks it on every page, as `lit` in hub.rs. */
    void lit(Canvas canvas, RectF rect, float round, float u) {
        around(canvas, rect, round, 3 * u, rim);
        around(canvas, rect, round, 2.3f * u, cursor);
        if (plain) fill(canvas, rect, round, chosen);
        else plate(canvas, rect, round, chosen, false, 0, u);
    }

    private void around(Canvas canvas, RectF rect, float round, float out, int color) {
        paint.setColor(color);
        float corner = bend == 0 ? 0 : round * bend + out;
        canvas.drawRoundRect(rect.left - out, rect.top - out, rect.right + out, rect.bottom + out, corner, corner, paint);
    }

    /** A thing that lies on a page: flat in the usual look, and made like all others in the big themes. */
    void tile(Canvas canvas, RectF rect, float round, int color, float u) {
        if (plain) fill(canvas, rect, round, color);
        else plate(canvas, rect, round, color, true, 0, u);
    }

    /** A thing that floats over the others and comes or goes. */
    void floating(Canvas canvas, RectF rect, float round, int color, float seen, float u) {
        paint.setShadowLayer(8 * u, 0, 3 * u, Color.argb(Math.round(76 * seen), 0, 0, 0));
        base(canvas, rect, round, clear(color, seen), u);
        paint.clearShadowLayer();
        if (plain) return;
        part.set(rect);
        part.inset(-9 * u, -9 * u);
        int depth = canvas.saveLayerAlpha(part, Math.round(255 * seen));
        plate(canvas, rect, round, color, true, 0, u);
        canvas.restoreToCount(depth);
    }

    /** What carries the shadow of a thing. Its corners never look out from below it. */
    void base(Canvas canvas, RectF rect, float round, int color, float u) {
        float in = plain ? 0 : 2.5f * u;
        part.set(rect);
        part.inset(in, in);
        fill(canvas, part, round, color);
    }

    /** The key of a color and the letter on it. Without a color it is plain. */
    int letter(int color, boolean full) {
        if (color == 0) return ink;
        if (color == accent && full) return onAccent;
        int[] own = keys.get(color);
        if (own != null) return own[full ? 3 : 1];
        return !plain ? ink : full ? Color.WHITE : mix(color, ink, 0.72f);
    }

    private void line(Canvas canvas, RectF rect, float round, float wide, int color) {
        paint.setStyle(Paint.Style.STROKE);
        paint.setStrokeWidth(wide);
        part.set(rect);
        part.inset(wide / 2, wide / 2);
        fill(canvas, part, round, color);
        paint.setStyle(Paint.Style.FILL);
    }

    /** As `plate` in outfit.rs. `raised` things have a shadow, and pressed ones go down into it. */
    private void plate(Canvas canvas, RectF rect, float round, int color, boolean raised, float push, float u) {
        float unit = Math.max(0.8f * u, Math.min(1.4f * u, Math.min(rect.width(), rect.height()) / 28));
        switch (outfit) {
            case "Nightdrive" -> {
                int light = mix(color, accent, 0.6f);
                for (int i = 3; i > 0; i--) {
                    part.set(rect);
                    part.inset(-1.3f * i * unit, -1.3f * i * unit);
                    fill(canvas, part, round + 3 * i * unit, clear(light, 0.13f));
                }
                fill(canvas, rect, round, color);
                line(canvas, rect, round, 1.6f * unit, light);
            }
            case "Pixel" -> {
                // Steps in place of corners: two bars that cross.
                float step = 2 * unit;
                paint.setColor(ink);
                canvas.drawRect(rect.left + step, rect.top, rect.right - step, rect.bottom, paint);
                canvas.drawRect(rect.left, rect.top + step, rect.right, rect.bottom - step, paint);
                paint.setColor(color);
                canvas.drawRect(rect.left + step, rect.top + step, rect.right - step, rect.bottom - step, paint);
                paint.setColor(clear(Color.WHITE, 0.5f));
                canvas.drawRect(rect.left + step, rect.top + step, rect.right - step, rect.top + 2 * step, paint);
                paint.setColor(clear(Color.BLACK, 0.22f));
                canvas.drawRect(rect.left + step, rect.bottom - 2 * step, rect.right - step, rect.bottom - step, paint);
            }
            case "Notebook" -> {
                // Drawn twice, and never quite the same.
                fill(canvas, rect, round, color);
                line(canvas, rect, round, 1.3f * unit, ink);
                part.set(rect.left + unit, rect.top - unit, rect.right, rect.bottom + 0.6f * unit);
                line(canvas, new RectF(part), 1.3f * round, 0.8f * unit, clear(ink, 0.55f));
            }
            case "Terminal" -> {
                fill(canvas, rect, 0, color);
                line(canvas, rect, 0, 1.2f * unit, clear(accent, 0.8f));
            }
            case "Pop" -> {
                if (raised) {
                    part.set(rect);
                    part.offset(2.4f * unit, 2.4f * unit);
                    fill(canvas, part, round, ink);
                }
                int depth = canvas.save();
                canvas.translate(1.6f * push * unit, 1.6f * push * unit);
                fill(canvas, rect, round, color);
                line(canvas, rect, round, 2 * unit, ink);
                canvas.restoreToCount(depth);
            }
            case "Gallery" -> {
                fill(canvas, rect, 0, color);
                line(canvas, rect, 0, 0.9f * unit, ink);
            }
            case "Drops" -> {
                shadow(canvas, rect, round, raised, push, u);
                fill(canvas, rect, round, color);
                gradient(canvas, rect, round, clear(Color.WHITE, 0.3f - 0.2f * push), clear(Color.WHITE, 0));
                line(canvas, rect, round, 1.1f * unit, clear(Color.WHITE, 0.45f));
            }
            case "Crossbar" -> {
                fill(canvas, rect, round, color);
                line(canvas, rect, round, 0.8f * unit, clear(edge, 0.65f + 0.35f * push));
            }
            case "Blades" -> {
                gradient(canvas, rect, round, mix(color, Color.WHITE, 0.08f), mix(color, Color.BLACK, 0.35f * (1 - push)));
                line(canvas, rect, round, 1.1f * unit, clear(accent, 0.55f + 0.45f * push));
            }
            case "Rails" -> {
                shadow(canvas, rect, round, raised, push, u);
                fill(canvas, rect, round, color);
                line(canvas, rect, round, 0.8f * unit, clear(edge, 0.8f));
            }
            case "Channel", "Square" -> {
                shadow(canvas, rect, round, raised, push, u);
                gradient(canvas, rect, round, color, mix(color, edge, 0.28f));
                line(canvas, rect, round, unit, edge);
            }
            default -> {
                // Paper, with a short shadow and the edge of its cut below it.
                float far = 1 - 0.8f * push;
                for (int i = 0; raised && i < 2; i++) {
                    float out = (i - 0.4f) * 1.1f * u;
                    part.set(rect.left - out, rect.top - out + 2.6f * far * u, rect.right + out, rect.bottom + out + 2.6f * far * u);
                    fill(canvas, part, round, clear(DUSK, 0.17f));
                }
                part.set(rect);
                part.offset(0, 1.5f * far * u);
                fill(canvas, part, round, mix(color, DUSK, 0.26f));
                part.set(rect);
                part.offset(0, 0.9f * push * u);
                fill(canvas, part, round, color);
            }
        }
    }

    /** A soft one, that gets smaller while a thing is pressed. */
    private void shadow(Canvas canvas, RectF rect, float round, boolean raised, float push, float u) {
        float near = 1 - 0.7f * push;
        for (int i = 0; raised && i < 3; i++) {
            float out = (i - 0.6f) * near * u;
            part.set(rect.left - out, rect.top - out + 1.6f * near * u, rect.right + out, rect.bottom + out + 1.6f * near * u);
            fill(canvas, part, round + out, clear(Color.BLACK, 0.08f));
        }
    }

    static int clear(int color, float alpha) {
        return color & 0xffffff | Math.round(255 * Math.max(0, Math.min(1, alpha))) << 24;
    }

    /** From one color at the top to another at the end. */
    void gradient(Canvas canvas, RectF rect, float round, int top, int low) {
        int high = Math.max(1, Math.round(rect.height()));
        long colors = (long) top << 32 | low & 0xffffffffL;
        LongSparseArray<Shader> own = shades.get(high);
        if (own == null) {
            // A pressed key passes through many heights.
            if (shades.size() > 40) shades.clear();
            shades.put(high, own = new LongSparseArray<>());
        }
        Shader shade = own.get(colors);
        if (shade == null) {
            if (own.size() > 40) own.clear();
            own.put(colors, shade = new LinearGradient(0, 0, 0, high, top, low, Shader.TileMode.CLAMP));
        }
        // The shade starts at 0, so one of them does for every key.
        paint.setColor(Color.BLACK);
        paint.setShader(shade);
        canvas.translate(0, rect.top);
        canvas.drawRoundRect(rect.left, 0, rect.right, rect.height(), round * bend, round * bend, paint);
        canvas.translate(0, -rect.top);
        paint.setShader(null);
    }

    /**
     * A key of the same glossy plastic as the bubbles of HOME, as in typing.rs. Without a color it is
     * plain. One that is off has only a breath of its color.
     */
    void cap(Canvas canvas, RectF rect, float round, int color, boolean full, float push, float u) {
        boolean bare = color == 0;
        if (!plain) {
            int[] own = keys.get(color);
            int face = bare ? mix(panel, cursor, 0.3f * push) : color == accent ? full ? color : mix(panel, color, 0.3f)
                    : own == null ? color : own[full ? 2 : 0];
            plate(canvas, rect, round, face, true, push, u);
            return;
        }
        int from = bright ? Color.WHITE : mix(row, Color.WHITE, 0.13f), to = bright ? 0xffe6f1f9 : mix(row, Color.BLACK, 0.12f);
        int top, low;
        float gloss = 0;
        if (bare) {
            top = mix(from, cursor, 0.3f * push);
            low = mix(to, cursor, 0.45f * push);
        } else if (full) {
            top = mix(color, Color.WHITE, 0.26f - 0.16f * push);
            low = mix(color, Color.BLACK, 0.03f + 0.1f * push);
            gloss = 0.42f - 0.2f * push;
        } else {
            top = bright ? mix(color, Color.WHITE, 0.74f) : mix(from, color, 0.26f);
            low = bright ? mix(color, Color.WHITE, 0.46f) : mix(to, color, 0.42f);
            gloss = bright ? 0.42f : 0.3f;
        }
        int shadow = !bare && full ? color : bright ? 0xff4d86ad : Color.BLACK;
        float near = 1 - 0.7f * push;
        // Four thin layers look as soft as a blur, and cost far less.
        for (int i = 0; i < 4; i++) {
            float grow = (i - 0.6f) * 1.1f * near * u;
            part.set(rect.left - grow, rect.top - grow + 2.4f * near * u, rect.right + grow, rect.bottom + grow + 2.4f * near * u);
            fill(canvas, part, round + grow, clear(shadow, !bare && full ? 0.13f : 0.09f));
        }
        gradient(canvas, rect, round, top, low);
        if (gloss == 0) return;
        if (!bright) gloss *= 0.6f;
        // Brightest at the upper edge: a shine that begins below it leaves a dark rim.
        gradient(canvas, rect, round, clear(Color.WHITE, 0.8f * gloss), clear(Color.WHITE, 0));
    }

    void icon(Canvas canvas, String name, float x, float y, float side, int color) {
        String sign = signs.get(name);
        if (sign != null) {
            // Its square is as high as the letters, and it stands on the lower edge.
            Typeface own = paint.getTypeface();
            paint.setTypeface(face(context, "Papercraft-Icons"));
            paint.setTextAlign(Paint.Align.LEFT);
            paint.setTextSize(side);
            paint.setColor(color);
            canvas.drawText(sign, x - side / 2, y + side / 2, paint);
            paint.setTypeface(own);
            return;
        }
        Bitmap picture = pictures.computeIfAbsent(name, which -> {
            try (InputStream in = context.getAssets().open("quick/" + which + ".png")) {
                Bitmap whole = BitmapFactory.decodeStream(in);
                // They are shown at many sizes, most of them smaller.
                if (whole != null) whole.setHasMipMap(true);
                return whole;
            } catch (IOException missing) {
                return null;
            }
        });
        if (picture == null) return;
        paint.setColor(Color.WHITE);
        PorterDuffColorFilter tint = tints.get(color);
        if (tint == null) {
            // A pressed key passes through many colors.
            if (tints.size() > 60) tints.clear();
            tints.put(color, tint = new PorterDuffColorFilter(color, PorterDuff.Mode.SRC_IN));
        }
        paint.setColorFilter(tint);
        canvas.drawBitmap(picture, null, new RectF(x - side / 2, y - side / 2, x + side / 2, y + side / 2), paint);
        paint.setColorFilter(null);
    }

    /** Letters of this size, for measuring them. */
    void size(float size) {
        paint.setTextSize(size * grow);
    }

    /** As much of a line as fits. */
    String fit(String text, float size, float room) {
        size(size);
        if (paint.measureText(text) <= room) return text;
        return text.substring(0, paint.breakText(text, true, Math.max(0, room - paint.measureText("\u2026")), null)).trim() + "\u2026";
    }

    /** A number that ends at `right`, as Cartigan writes it: in its strongest letters, a third of them below the middle. */
    void number(Canvas canvas, String text, float right, float y, float size, int color) {
        Typeface own = paint.getTypeface();
        paint.setTypeface(strong);
        paint.setLetterSpacing(plain ? -0.018f : 0);
        paint.setTextAlign(Paint.Align.RIGHT);
        paint.setTextSize(Math.round(size) * swell);
        paint.setColor(color);
        canvas.drawText(text, right, Math.round(y + 0.34f * size), paint);
        paint.setLetterSpacing(0);
        paint.setTypeface(own);
    }

    void text(Canvas canvas, String text, float x, float y, float size, float room, int color, Paint.Align align) {
        paint.setTextAlign(align);
        size(size);
        float wide = paint.measureText(text);
        if (wide > room) size(size * room / wide);
        paint.setColor(color);
        canvas.drawText(text, x, y - (paint.ascent() + paint.descent()) / 2, paint);
    }
}

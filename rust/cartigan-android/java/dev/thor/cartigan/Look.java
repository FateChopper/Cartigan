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
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.HashMap;
import java.util.Map;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/** The colors, letters and icons of Cartigan for what Java draws on top of other apps. See theme.rs. */
final class Look {
    private static Typeface face;
    /** The theme that face belongs to. */
    private static String faceOf;
    private static final Map<String, Bitmap> pictures = new HashMap<>();

    private static final int CURSOR = 0xff00c6da;
    /** The color of a shadow on paper, as shade in paint.rs. */
    private static final int DUSK = 0xff2a1c33;

    /** The light around what is chosen. */
    final int cursor;
    final int panel, row, ink, muted, accent, onAccent, edge, groove;
    /** What is chosen, and the line around its light, as `chosen` and `rim` in theme.rs. */
    final int chosen, rim;
    /** QWERTY and the like, as in typing.rs. */
    final String letters;
    final boolean still, bright;
    /** Whether keys can be felt, and how strong, from 0 to 2. */
    final boolean felt;
    final int strength;
    /** From the top of a page to its end, as on HOME. */
    final int sky, ground;
    final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.FILTER_BITMAP_FLAG);
    private final Context context;
    /** A theme from the store that is made of paper, and the colors its paper comes in. */
    private final boolean paper;
    private final int[] papers;
    /** How much of a round corner the theme leaves. */
    private final float corner;
    private final SparseArray<LongSparseArray<Shader>> shades = new SparseArray<>();
    private final RectF part = new RectF();
    private final SparseArray<PorterDuffColorFilter> tints = new SparseArray<>();

    Look(Context context) {
        this.context = context;
        String text = "\"theme\":\"Light\"";
        try {
            text = new String(Files.readAllBytes(new File(context.getFilesDir(), "prefs.json").toPath()), StandardCharsets.UTF_8);
        } catch (IOException none) {
            // Nothing was ever changed.
        }
        String theme = word(text, "theme", "Light");
        letters = word(text, "letters", "Qwerty");
        still = text.contains("\"reducedMotion\":true");
        felt = !text.contains("\"haptics\":false");
        strength = switch (word(text, "rumble", "Medium")) { case "Light" -> 0; case "Strong" -> 2; default -> 1; };
        bright = theme.equals("Light");
        boolean black = theme.equals("Amoled");
        String outfit = word(text, "outfit", "");
        JSONObject worn = worn(outfit);
        if (worn != null) {
            JSONObject own = worn.optJSONObject(bright ? "light" : black ? "black" : "dark");
            panel = color(own, "panel");
            row = color(own, "row");
            ink = color(own, "ink");
            muted = color(own, "muted");
            accent = color(own, "accent");
            onAccent = color(own, "onAccent");
            edge = color(own, "edge");
            cursor = rim = color(own, "cursor");
            chosen = mix(panel, cursor, bright ? 0.2f : 0.3f);
            groove = mix(row, edge, 0.5f);
            sky = ground = color(own, "back");
            corner = (float) worn.optDouble("corner", 1);
            paper = worn.optString("keys").equals("paper");
            JSONArray all = worn.optJSONArray("papers");
            papers = new int[all == null ? 0 : all.length()];
            for (int i = 0; i < papers.length; i++) papers[i] = Color.parseColor(all.optString(i, "#000000"));
            letter(outfit, "themes/" + outfit + "/Title.ttf");
            return;
        }
        paper = false;
        papers = new int[0];
        corner = 1;
        cursor = CURSOR;
        panel = bright ? 0xfffcffff : black ? 0xff292d32 : 0xff172c47;
        row = bright ? 0xfff4fbfb : black ? 0xff33383e : 0xff1f3753;
        ink = bright ? 0xff1c413e : black ? 0xfff6f9fb : 0xfff6ffff;
        muted = bright ? 0xff50736e : black ? 0xffbec7cb : 0xffbcd4ef;
        accent = bright ? 0xff006c62 : black ? 0xffa9e6de : 0xff62f6dc;
        onAccent = bright ? Color.WHITE : Color.BLACK;
        chosen = mix(panel, CURSOR, bright ? 0.2f : 0.3f);
        rim = bright ? 0xff0094a3 : CURSOR;
        edge = bright ? 0xff8bc5bf : black ? 0xff63807f : 0xff39878a;
        groove = bright ? 0xffcfe6e2 : black ? 0xff454c53 : 0xff2b4c66;
        sky = bright ? 0xfffbfdfe : black ? Color.BLACK : 0xff17273f;
        ground = bright ? 0xffcfe5f6 : black ? 0xff0b1118 : 0xff0e2140;
        letter("", "Title.ttf");
    }

    private void letter(String theme, String file) {
        if (face == null || !theme.equals(faceOf)) {
            try {
                face = Typeface.createFromAsset(context.getAssets(), file);
            } catch (RuntimeException missing) {
                face = Typeface.DEFAULT_BOLD;
            }
            faceOf = theme;
        }
        paint.setTypeface(face);
    }

    /** The theme from the store that is on, or nothing. See outfit.rs. */
    private JSONObject worn(String name) {
        if (!name.matches("[a-z0-9-]+")) return null;
        try (InputStream in = context.getAssets().open("themes/" + name + "/theme.json")) {
            // Streams can hand over all of it at once only since Android 13.
            ByteArrayOutputStream all = new ByteArrayOutputStream();
            byte[] part = new byte[4096];
            for (int got = in.read(part); got > 0; got = in.read(part)) all.write(part, 0, got);
            return new JSONObject(new String(all.toByteArray(), StandardCharsets.UTF_8));
        } catch (IOException | JSONException gone) {
            return null;
        }
    }

    private static int color(JSONObject from, String name) {
        try {
            return Color.parseColor(from.optString(name));
        } catch (RuntimeException broken) {
            return Color.GRAY;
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
        canvas.drawRoundRect(rect, round * corner, round * corner, paint);
    }

    /** Something chosen: tinted glass in the light that marks it on every page, as `lit` in hub.rs. */
    void lit(Canvas canvas, RectF rect, float round, float u) {
        around(canvas, rect, round, 3 * u, rim);
        around(canvas, rect, round, 2.3f * u, cursor);
        fill(canvas, rect, round, chosen);
    }

    private void around(Canvas canvas, RectF rect, float round, float out, int color) {
        paint.setColor(color);
        float bend = round * corner + out;
        canvas.drawRoundRect(rect.left - out, rect.top - out, rect.right + out, rect.bottom + out, bend, bend, paint);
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
        canvas.drawRoundRect(rect.left, 0, rect.right, rect.height(), round * corner, round * corner, paint);
        canvas.translate(0, -rect.top);
        paint.setShader(null);
    }

    /**
     * A key of the same glossy plastic as the bubbles of HOME, as in typing.rs. Without a color it is
     * plain. One that is off has only a breath of its color.
     */
    void cap(Canvas canvas, RectF rect, float round, int color, boolean full, float push, float u) {
        boolean plain = color == 0;
        if (paper) {
            int own = plain ? mix(panel, cursor, 0.3f * push) : mix(panel, tone(color), full ? 1 : 0.34f);
            sheet(canvas, rect, round, own, push, u);
            return;
        }
        int from = bright ? Color.WHITE : mix(row, Color.WHITE, 0.13f), to = bright ? 0xffe6f1f9 : mix(row, Color.BLACK, 0.12f);
        int top, low;
        float gloss = 0;
        if (plain) {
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
        int shadow = !plain && full ? color : bright ? 0xff4d86ad : Color.BLACK;
        float near = 1 - 0.7f * push;
        // Four thin layers look as soft as a blur, and cost far less.
        for (int i = 0; i < 4; i++) {
            float grow = (i - 0.6f) * 1.1f * near * u;
            part.set(rect.left - grow, rect.top - grow + 2.4f * near * u, rect.right + grow, rect.bottom + grow + 2.4f * near * u);
            fill(canvas, part, round + grow, clear(shadow, !plain && full ? 0.13f : 0.09f));
        }
        gradient(canvas, rect, round, top, low);
        if (gloss == 0) return;
        if (!bright) gloss *= 0.6f;
        // Brightest at the upper edge: a shine that begins below it leaves a dark rim.
        gradient(canvas, rect, round, clear(Color.WHITE, 0.8f * gloss), clear(Color.WHITE, 0));
    }

    /** A flat piece of paper with a short shadow and the edge of its cut below it, as strip in hub.rs. */
    private void sheet(Canvas canvas, RectF rect, float round, int color, float push, float u) {
        float far = 1 - 0.8f * push;
        for (int i = 0; i < 2; i++) {
            float grow = (i - 0.4f) * 1.1f * u;
            part.set(rect.left - grow, rect.top - grow + 2.6f * far * u, rect.right + grow, rect.bottom + grow + 2.6f * far * u);
            fill(canvas, part, round, clear(DUSK, 0.17f));
        }
        part.set(rect);
        part.offset(0, 1.5f * far * u);
        fill(canvas, part, round, mix(color, DUSK, 0.26f));
        part.set(rect);
        part.offset(0, 0.9f * push * u);
        fill(canvas, part, round, color);
    }

    /** The paper that comes closest to a color. The one of the theme itself stays as it is. */
    private int tone(int color) {
        if (color == accent) return color;
        int best = color;
        double near = Double.MAX_VALUE;
        for (int own : papers) {
            double far = Math.pow(Color.red(own) - Color.red(color), 2) + Math.pow(Color.green(own) - Color.green(color), 2)
                    + Math.pow(Color.blue(own) - Color.blue(color), 2);
            if (far < near) {
                near = far;
                best = own;
            }
        }
        return best;
    }

    void icon(Canvas canvas, String name, float x, float y, float side, int color) {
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

    /** As much of a line as fits. */
    String fit(String text, float size, float room) {
        paint.setTextSize(size);
        if (paint.measureText(text) <= room) return text;
        return text.substring(0, paint.breakText(text, true, Math.max(0, room - paint.measureText("\u2026")), null)).trim() + "\u2026";
    }

    void text(Canvas canvas, String text, float x, float y, float size, float room, int color, Paint.Align align) {
        paint.setTextAlign(align);
        paint.setTextSize(size);
        float wide = paint.measureText(text);
        if (wide > room) paint.setTextSize(size * room / wide);
        paint.setColor(color);
        canvas.drawText(text, x, y - (paint.ascent() + paint.descent()) / 2, paint);
    }
}

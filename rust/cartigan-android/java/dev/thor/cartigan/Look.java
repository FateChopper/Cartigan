package dev.thor.cartigan;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.PorterDuff;
import android.graphics.PorterDuffColorFilter;
import android.graphics.RectF;
import android.graphics.Typeface;
import android.util.SparseArray;
import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.HashMap;
import java.util.Map;

/** The colors, letters and icons of Cartigan for what Java draws on top of other apps. See theme.rs. */
final class Look {
    private static Typeface face;
    private static final Map<String, Bitmap> pictures = new HashMap<>();

    final int panel, row, ink, muted, accent, onAccent, edge, groove;
    /** QWERTY and the like, as in typing.rs. */
    final String letters;
    final boolean still;
    final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.FILTER_BITMAP_FLAG);
    private final Context context;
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
        still = text.contains("\"reduced_motion\":true");
        boolean bright = theme.equals("Light"), black = theme.equals("Amoled");
        panel = bright ? 0xfffcffff : black ? 0xff292d32 : 0xff172c47;
        row = bright ? 0xfff4fbfb : black ? 0xff33383e : 0xff1f3753;
        ink = bright ? 0xff1c413e : 0xfff6ffff;
        muted = bright ? 0xff50736e : black ? 0xffbec7cb : 0xffbcd4ef;
        accent = bright ? 0xff006c62 : black ? 0xffa9e6de : 0xff62f6dc;
        onAccent = bright ? Color.WHITE : Color.BLACK;
        edge = bright ? 0xff8bc5bf : black ? 0xff63807f : 0xff39878a;
        groove = bright ? 0xffcfe6e2 : black ? 0xff454c53 : 0xff2b4c66;
        if (face == null) {
            try {
                face = Typeface.createFromAsset(context.getAssets(), "Nunito-Bold.ttf");
            } catch (RuntimeException missing) {
                face = Typeface.DEFAULT_BOLD;
            }
        }
        paint.setTypeface(face);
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
        canvas.drawRoundRect(rect, round, round, paint);
    }

    void icon(Canvas canvas, String name, float x, float y, float side, int color) {
        Bitmap picture = pictures.computeIfAbsent(name, which -> {
            try (InputStream in = context.getAssets().open("quick/" + which + ".png")) {
                return BitmapFactory.decodeStream(in);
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

    void text(Canvas canvas, String text, float x, float y, float size, float room, int color, Paint.Align align) {
        paint.setTextAlign(align);
        paint.setTextSize(size);
        float wide = paint.measureText(text);
        if (wide > room) paint.setTextSize(size * room / wide);
        paint.setColor(color);
        canvas.drawText(text, x, y - (paint.ascent() + paint.descent()) / 2, paint);
    }
}

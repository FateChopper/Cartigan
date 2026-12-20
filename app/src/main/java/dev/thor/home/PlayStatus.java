package dev.thor.home;

import android.graphics.Canvas;
import android.graphics.Typeface;
import android.text.TextPaint;
import android.text.TextUtils;

/** One typography and spacing system for all three gameplay faces. */
final class PlayStatus {
    final Typeface face;
    String clock = "--:--";
    int battery = -1;
    boolean charging;
    private final TextPaint paint = new TextPaint(TextPaint.ANTI_ALIAS_FLAG);

    PlayStatus(Typeface face) {
        this.face = face;
        paint.setTypeface(face);
    }

    private void label(Canvas c, String text, float center, float baseline, float width, float size, int ink) {
        paint.setColor(ink);
        paint.setTextSize(size);
        String fit = TextUtils.ellipsize(text, paint, width, TextUtils.TruncateAt.END).toString();
        c.drawText(fit, center - paint.measureText(fit) / 2, baseline, paint);
    }

    void draw(Canvas c, float width, float u, long minutes, boolean running, boolean dark, boolean poster) {
        int ink = dark ? 0xfff5fbff : 0xff162f41;
        int paper = poster ? 0xec0e2130 : dark ? 0xff203443 : 0xffffffff;
        int green = dark ? 0xff65e8bf : 0xff137960;
        float x = width / 2;
        paint.setColor(paper);
        c.drawRoundRect(14*u, 9*u, width-14*u, 40*u, 16*u, 16*u, paint);
        label(c, clock, 68*u, 30*u, 94*u, 16*u, ink);
        String elapsed = minutes/60 + ":" + (minutes%60 < 10 ? "0" : "") + minutes%60;
        label(c, running ? "Now running" : "Now playing", x-23*u, 30*u, 102*u, 15*u, ink);
        paint.setColor(green);
        c.drawCircle(x+33*u, 24.5f*u, 2*u, paint);
        label(c, elapsed, x+63*u, 30*u, 48*u, 15*u, ink);
        if (battery < 0 || battery > 100) return;
        label(c, battery+"%", width-76*u, 30*u, 46*u, 15*u, ink);
        float left = width-48*u;
        paint.setColor(charging ? green : ink);
        c.drawRoundRect(left, 18*u, left+22*u, 31*u, 3*u, 3*u, paint);
        c.drawRoundRect(left+23*u, 22*u, left+25*u, 27*u, u, u, paint);
        paint.setColor(paper);
        c.drawRoundRect(left+2*u, 20*u, left+20*u, 29*u, u, u, paint);
        paint.setColor(charging ? green : ink);
        if (charging) {
            c.drawRoundRect(left-61*u, 23.5f*u, left-52*u, 25.5f*u, u, u, paint);
            c.drawRoundRect(left-57.5f*u, 20*u, left-55.5f*u, 29*u, u, u, paint);
        }
        if (battery > 0)
            c.drawRoundRect(left+3*u, 21*u, left+(3+.16f*battery)*u, 28*u, u, u, paint);
    }
}

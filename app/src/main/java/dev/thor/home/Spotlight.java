package dev.thor.home;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.RectF;
import android.graphics.Shader;
import android.text.TextPaint;
import android.text.TextUtils;

/** Draw the cover or a layered coastal scene without allocating a second bitmap. */
final class Spotlight {
    private final TextPaint paint = new TextPaint(Paint.ANTI_ALIAS_FLAG | Paint.FILTER_BITMAP_FLAG);
    private final RectF target = new RectF();
    private void text(Canvas c, String value, float left, float baseline, float size, float width) {
        paint.setTextSize(size);
        paint.setColor(Color.WHITE);
        CharSequence fit = TextUtils.ellipsize(value,paint,width,TextUtils.TruncateAt.END);
        c.drawText(fit.toString(),left,baseline,paint);
    }

    /** One large line, or two compact lines clear of the cartridge's travel. */
    private void title(Canvas c, String name, float left, float baseline, float unit, float width) {
        String value=name.replace('\n',' ').replace('\r',' ').trim();
        if (value.isEmpty()) value="Playing";

        paint.setColor(Color.WHITE);
        paint.setTextSize(30*unit);
        if (paint.measureText(value)<=width) {
            c.drawText(value,left,baseline,paint);
            return;
        }
        paint.setTextSize(22*unit);
        int count=paint.breakText(value,true,width,null);
        if (count>=value.length()) {
            c.drawText(value,left,baseline,paint);
            return;
        }
        // Prefer whole words. For a long unspaced title, back up to a safe
        // character boundary instead of slicing a UTF-16 surrogate pair.
        java.text.BreakIterator lines=java.text.BreakIterator.getLineInstance();
        lines.setText(value);
        int split=lines.preceding(count+1);
        if (split<=0) {
            java.text.BreakIterator chars=java.text.BreakIterator.getCharacterInstance();
            chars.setText(value);
            split=Math.max(0,chars.preceding(count+1));
        }
        if (split>0) c.drawText(value.substring(0,split).trim(),left,baseline-25*unit,paint);
        text(c,value.substring(split).trim(),left,baseline,22*unit,width);
    }

    private void platform(Canvas c, boolean app, float left, float top, float unit, int tint) {
        paint.setColor(tint);
        if (app) {
            for (int i=0;i<4;i++) {
                float x=left+(i%2)*9*unit, y=top+(i/2)*9*unit;
                c.drawRoundRect(x,y,x+7*unit,y+7*unit,2*unit,2*unit,paint);
            }
        } else {
            for (int i=0;i<2;i++) {
                float y=top+i*9*unit;
                paint.setColor(tint);
                c.drawRoundRect(left,y,left+18*unit,y+7*unit,2*unit,2*unit,paint);
                paint.setColor(0xff071724);
                c.drawRoundRect(left+2*unit,y+2*unit,left+16*unit,y+5*unit,unit,unit,paint);
            }
        }
    }

    private void ramp(Canvas c, float w, float h, float start, float end, int from, int to) {
        paint.setColor(Color.WHITE);
        paint.setShader(new LinearGradient(0,start,0,end,from,to,Shader.TileMode.CLAMP));
        c.drawRect(0,0,w,h,paint);
        paint.setShader(null);
    }

    void draw(Canvas c, int width, int height, int controls, Bitmap art,
              String name, String system, long minutes, int accent, boolean dark, boolean details, PlayStatus status) {
        if (width<=0 || height<=0) return;
        final float room=height-Math.min(height/3,Math.max(0,controls));
        final float unit=Math.min(width/424f,room/300f);
        final float margin=24*unit;
        paint.setColor(0xff11212f);
        c.drawRect(0,0,width,height,paint);
        if (art == null || art.isRecycled()) {
            Beacon.draw(c,paint,width,room,accent,dark);
            if (!details) return;
        } else {
            float fit=Math.max(width/(float)art.getWidth(),room/art.getHeight());
            float w=fit*art.getWidth(), h=fit*art.getHeight();
            float x=(width-w)*.5f, y=(room-h)*.42f;
            target.set(x,y,x+w,y+h);
            paint.setColor(Color.WHITE);
            c.drawBitmap(art,null,target,paint);
        }
        ramp(c,width,height,0,room*.36f,0xd1091829,0x00091829);
        // Keep the first line legible even over a white poster.
        ramp(c,width,height,room*.50f,room*.71f,0x00071724,0xcf071724);
        ramp(c,width,height,room*.71f,room,0x00071724,0xff071724);
        boolean app="Android".equalsIgnoreCase(system);
        status.draw(c,width,unit,minutes,app,true,true);
        paint.setTypeface(status.face);
        title(c,name,margin,room-43*unit,unit,width-2*margin);
        if (!system.isEmpty()) {
            int tint=Color.rgb(136+Color.red(accent)/3,158+Color.green(accent)/3,
                               164+Color.blue(accent)/3);
            platform(c,app,margin,room-31*unit,unit,tint);
            text(c,system,margin+26*unit,room-17*unit,16*unit,width-2*margin-26*unit);
        }
    }
}

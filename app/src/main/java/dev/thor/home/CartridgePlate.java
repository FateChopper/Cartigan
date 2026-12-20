package dev.thor.home;

import android.graphics.*;
import android.graphics.drawable.Drawable;

/** A tiny game cartridge under the cached cover. There is no image allocation on bind. */
final class CartridgePlate extends Drawable {
    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private int alpha = 255;

    private void color(int c) {
        paint.setColor(c);
        paint.setAlpha(alpha);
    }

    @Override public void draw(Canvas canvas) {
        Rect bounds=getBounds();
        int save=canvas.save();
        canvas.translate(bounds.left,bounds.top);
        canvas.scale(bounds.width()/48f,bounds.height()/48f);
        color(0xff366562);
        canvas.drawRoundRect(3,1,45,47,5,5,paint);
        color(0xffa1d1c9);
        canvas.drawRoundRect(4.5f,2,43.5f,44,4,4,paint);
        color(0xffedfffb);
        canvas.drawRoundRect(7,5,41,38,3,3,paint);
        color(PocketStyle.ACCENT);
        for(int x=14;x<=32;x+=3) canvas.drawRoundRect(x,40,x+2,43,1,1,paint);
        canvas.restoreToCount(save);
    }
    @Override public void setAlpha(int a){alpha=a;invalidateSelf();}
    @Override public void setColorFilter(ColorFilter filter){paint.setColorFilter(filter);invalidateSelf();}
    @Override public int getOpacity(){return PixelFormat.TRANSLUCENT;}
}


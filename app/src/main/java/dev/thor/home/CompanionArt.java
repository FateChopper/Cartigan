package dev.thor.home;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RectF;
import android.graphics.Shader;
import android.text.TextPaint;
import android.text.TextUtils;

/** One passive lower-screen composition. Coordinates below are relative to a 424 by 300 stage. */
final class CompanionArt {
    private final TextPaint paint = new TextPaint(Paint.ANTI_ALIAS_FLAG | Paint.FILTER_BITMAP_FLAG);
    private final Path curve = new Path();
    private final RectF bounds = new RectF();
    private static final int[] INKS = {
        0xff137f85, 0xff5266cc, 0xffbd5079, 0xffb3672e,
        0xff6656bc, 0xff148362, 0xffb53b44, 0xff256cad
    };
    private final LinearGradient sky = new LinearGradient(0,74,0,181,
        0xff5671ca,0xffffcca1,Shader.TileMode.CLAMP);
    private final LinearGradient reflection = new LinearGradient(-20,0,20,0,
        new int[]{0x00ffffff,0xffffffff,0x00ffffff},null,Shader.TileMode.CLAMP);
    private int signature;
    private int ink = INKS[0];

    // Compute once per title, outside the animation loop. A custom platform
    // keeps its own color and four-bar stamp without needing a logo download.
    void identify(String system) {
        String name = system == null ? "" : system.trim().toLowerCase(java.util.Locale.ROOT);
        signature = (name.isEmpty() ? "library" : name).hashCode();
        ink = "android".equals(name) ? 0xff238468 : INKS[signature & 7];
    }

    private static int mix(int a, int b, float t) {
        return Color.rgb(Math.round(Color.red(a)*(1-t)+Color.red(b)*t),
            Math.round(Color.green(a)*(1-t)+Color.green(b)*t),
            Math.round(Color.blue(a)*(1-t)+Color.blue(b)*t));
    }

    private void box(Canvas c, float x, float y, float w, float h, float r, int color) {
        paint.setColor(color);
        c.drawRoundRect(x,y,x+w,y+h,r,r,paint);
    }

    private void label(Canvas c, String s, float x, float y, float size, float limit, int ink) {
        paint.setColor(ink);
        paint.setTextSize(size);
        float width = paint.measureText(s);
        if (width > limit) paint.setTextSize(Math.max(size*.76f, size*limit/width));
        String fitted = TextUtils.ellipsize(s,paint,limit,TextUtils.TruncateAt.END).toString();
        c.drawText(fitted,x-paint.measureText(fitted)/2,y,paint);
    }

    private void backdrop(Canvas c, int w, int h, int accent, boolean dark) {
        int base = dark ? 0xff101924 : 0xfffafdff;
        int tint = mix(base,accent,dark?.22f:.18f);
        paint.setShader(new LinearGradient(0,0,0,h,base,tint,Shader.TileMode.CLAMP));
        c.drawRect(0,0,w,h,paint);
        paint.setShader(null);
        float d = Math.max(8, Math.min(w,h)/30f);
        paint.setColor(mix(base,accent,dark?.32f:.16f));
        for (float y=d/2;y<h*.53f;y+=d) {
            for (float x=d/2;x<w;x+=d) c.drawCircle(x,y,d*.062f,paint);
        }
        for (int i=0;i<3;i++) {
            curve.reset();
            curve.moveTo(0,h*(.50f+i*.105f));
            curve.cubicTo(w*.34f,h*(.84f-i*.12f),w*.74f,h*(.26f+i*.28f),w,h*(.46f+i*.074f));
            curve.lineTo(w,h); curve.lineTo(0,h); curve.close();
            paint.setColor(mix(tint,base,new float[]{.30f,.62f,.88f}[i]));
            c.drawPath(curve,paint);
        }
    }

    private void landscape(Canvas c) {
        paint.setShader(sky);
        c.drawRect(151,74,273,181,paint);
        paint.setShader(null);
        paint.setColor(0xffffe7b4);
        c.drawCircle(235,114,18,paint);
        paint.setColor(0xff695792);
        curve.reset();
        curve.moveTo(151,143); curve.lineTo(176,107); curve.lineTo(205,135);
        curve.lineTo(215,125); curve.lineTo(251,147); curve.lineTo(273,114);
        curve.lineTo(273,181); curve.lineTo(151,181); curve.close();
        c.drawPath(curve,paint);
        paint.setColor(0xff233e66);
        curve.reset(); curve.moveTo(151,134);
        curve.cubicTo(190,137,205,179,273,131);
        curve.lineTo(273,181); curve.lineTo(151,181); curve.close();
        c.drawPath(curve,paint);
        box(c,151,159,122,22,0,0xff28667d);
        for (int i=0;i<4;i++) box(c,220+i*2,160+i*5,23-i*5,1,1,0xfffed6af);
    }

    private void fit(Canvas c, Bitmap art, float x, float y, float w, float h) {
        float ratio=Math.min(w/art.getWidth(),h/art.getHeight());
        float rx=art.getWidth()*ratio/2, ry=art.getHeight()*ratio/2;
        bounds.set(x-rx,y-ry,x+rx,y+ry);
        paint.setColor(Color.WHITE);
        c.drawBitmap(art,null,bounds,paint);
    }

    private void cartridge(Canvas c, Bitmap art, int accent, boolean dark) {
        int white=mix(dark?0xff455968:0xfffcfeff,ink,.12f);
        int edge=mix(dark?0xff10212f:0xff91b5be,ink,.35f);
        box(c,137,64,150,145,16,0x12305466);
        box(c,140,56,144,145,13,edge);
        box(c,140,52,144,145,13,white);
        // Molded shoulder and a narrow highlight above each recessed grip.
        box(c,152,53,120,1.25f,.62f,0x99ffffff);
        int groove = mix(white,edge,.62f);
        for (int i=0;i<11;i++) {
            float x = 171+i*7.8f;
            box(c,x,58,4,10,2,0x88ffffff);
            box(c,x,57,4,10,2,groove);
        }
        for (int i=0;i<4;i++) {
            int h=3+((signature >>> (3+i*2)) & 3);
            box(c,258+4*i,66-h,2.6f,h,1,ink);
        }
        box(c,148,71,128,113,9,edge);
        box(c,149,69,126,3,1.5f,ink);
        box(c,150,73,124,109,8,dark?0xff1d2b3c:0xffe8f3f5);
        if (art==null) {
            c.save();
            curve.reset();
            curve.addRoundRect(151,74,273,181,7,7,Path.Direction.CW);
            c.clipPath(curve);
            landscape(c);
            c.restore();
        } else {
            fit(c,art,212,127.5f,122,107);
        }
        box(c,193,188,38,4,2,ink);
        for (int i=0;i<2;i++) {
            float x = i==0?154:240;
            box(c,x,188,30,1.25f,.6f,edge);
            box(c,x,191,30,1.25f,.6f,edge);
        }
    }

    /** Move one cached highlight along the molded lips, clear of the cover. */
    void glint(Canvas c, float sine) {
        c.save();
        c.translate(212 + 162 * sine, 0);
        paint.setShader(reflection);
        box(c,-20,53,40,1.5f,.75f,Color.WHITE);
        box(c,-20,69,40,2,1,0x88ffffff);
        paint.setShader(null);
        c.restore();
    }

    /** The reverse has contacts instead of a mirrored label. */
    void object(Canvas c, Bitmap art, int accent, boolean dark, boolean gallery, boolean back) {
        if (gallery && art!=null) {
            fit(c,art,212,126,366,161);
        } else if (!back) {
            cartridge(c,art,accent,dark);
        } else {
            int shell = mix(dark ? 0xff455968 : 0xfffcfeff,ink,.12f);
            int edge = mix(dark ? 0xff10212f : 0xff91b5be,ink,.35f);
            box(c,140,56,144,145,13,edge);
            box(c,140,52,144,145,13,shell);
            box(c,153,66,118,64,6,mix(shell,edge,.39f));
            for (int i=0;i<2;i++) {
                float x = i==0?161:263;
                box(c,x-3,71,6,6,3,edge);
                box(c,x-2,73.5f,4,1,.4f,0xafffffff);
            }
            box(c,167,83,90,6,3,ink);
            box(c,167,99,52,4,2,edge);
            box(c,167,109,69,4,2,edge);
            box(c,154,143,116,53,4,0xff23394a);
            for (int i=0;i<9;i++) {
                box(c,159+i*12,150,10,43,2,0xffc58636);
                box(c,160+i*12,151,8,37,2,0xffffda80);
                box(c,160+i*12,158,8,5,1,0xfffff6bd);
                box(c,160+i*12,180,8,3,1,0xffecab42);
            }
        }
    }

    void drawBase(Canvas c, int width, int height, int reserve, int accent, boolean dark,
              boolean details, Bitmap art, String title, String system, long minutes, PlayStatus status) {
        if (width<=0 || height<=0) return;
        int room = height - Math.min(Math.max(0,reserve),height/3);
        int ink = dark ? 0xfff1faff : 0xff132d38;
        int muted = mix(ink,accent,.26f);
        backdrop(c,width,height,accent,dark);
        if (art != null && art.isRecycled()) art = null;
        if (!details && art!=null) {
            fit(c,art,width*.5f,room*.5f,width*.96f,room*.96f);
            return;
        }
        float s = Math.min(width/424f,room/300f);
        c.save();
        c.translate((width-s*424)/2,(room-s*300)/2);
        c.scale(s,s);
        if (details) {
            status.draw(c,424,1,minutes,"Android".equalsIgnoreCase(system),dark,false);
            paint.setTypeface(status.face);
            String name = title.replace('\n',' ').replace('\r',' ').trim();
            label(c,name.isEmpty()?"Playing":name,212,240,26,378,ink);
            label(c,system,212,267,16,352,muted);
        } else {
            c.translate(212,150);
            c.scale(1.65f,1.65f);
            c.translate(-212,-127);
            cartridge(c,art,accent,dark);
        }
        c.restore();
    }
}

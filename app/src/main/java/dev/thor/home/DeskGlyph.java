package dev.thor.home;

import android.graphics.*;
import android.graphics.drawable.Drawable;

/** Native key hints and a single ink family for the console settings. */
final class DeskGlyph extends Drawable {
    enum Shape {
        DEVICE, LOWER, KEYBOARD, BUTTONS, MOON, EQ, TIMER, SWITCH, TYPING,
        VOLUME, HEADSET, BLUETOOTH, USB, TV, PAUSE, ACCESS, BACK, SELECT, APPS, CARTRIDGE, HOME
    }
    private static final int[] LEVELS = {3,6,9,5,2};
    private final Shape shape;
    private final Paint pen = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Path moon;
    private boolean selected;
    private int opacity = 255;

    static Shape forRow(String id) {
        return switch(id) {
            case "keyboard.settings","keyboard.hardware" -> Shape.KEYBOARD;
            case "keyboard.picker" -> Shape.SWITCH;
            case "keyboard.test" -> Shape.TYPING;
            case "keyboard.lower" -> Shape.LOWER;
            case "ayn.on","ayn.off" -> Shape.BUTTONS;
            case "volume.on","volume.off","audio.speaker" -> Shape.VOLUME;
            case "audio.wired" -> Shape.HEADSET;
            case "audio.bluetooth" -> Shape.BLUETOOTH;
            case "audio.usb" -> Shape.USB;
            case "audio.hdmi" -> Shape.TV;
            case "audio.off","audio.on" -> Shape.EQ;
            case "sleep.pauseOff","sleep.pauseOn" -> Shape.PAUSE;
            case "sleep.on","sleep.off","sleep.now" -> Shape.MOON;
            default -> id.startsWith("sleep.") ? Shape.TIMER : Shape.ACCESS;
        };
    }

    DeskGlyph(Shape shape, int size) {
        this.shape = shape;
        setBounds(0,0,size,size);
        pen.setStrokeCap(Paint.Cap.ROUND);
        pen.setStrokeJoin(Paint.Join.ROUND);
        if (shape==Shape.MOON) {
            moon = new Path();
            moon.moveTo(13,3);
            moon.cubicTo(0,3,1,21,12,21);
            moon.cubicTo(17,21,20,18,21,14);
            moon.cubicTo(14,17,8,9,13,3);
        } else moon = null;
    }

    @Override public boolean isStateful() { return shape==Shape.SELECT; }

    @Override protected boolean onStateChange(int[] state) {
        boolean active=false;
        for (int attr : state) {
            if (attr==android.R.attr.state_focused || attr==android.R.attr.state_pressed) active=true;
        }
        if (selected==active) return false;
        selected=active;
        invalidateSelf();
        return true;
    }

    private void tint(int color) {
        pen.setColor(color);
        pen.setAlpha(opacity);
    }

    @Override public void draw(Canvas c) {
        int save = c.save();
        Rect b=getBounds();
        c.translate(b.left,b.top);
        c.scale(b.width()/24f,b.height()/24f);
        if (shape==Shape.SELECT || shape==Shape.BACK) {
            if (shape==Shape.SELECT && !selected) {
                tint(PocketStyle.MUTED);
                pen.setStyle(Paint.Style.STROKE);
                pen.setStrokeWidth(2);
                c.drawLine(10,7,15,12,pen);
                c.drawLine(15,12,10,17,pen);
            } else {
                pen.setStyle(Paint.Style.FILL);
                tint(PocketStyle.ACCENT);
                c.drawCircle(12,12,11,pen);
                tint(PocketStyle.ON_ACCENT);
                pen.setTypeface(Typeface.DEFAULT_BOLD);
                pen.setTextAlign(Paint.Align.CENTER);
                pen.setTextSize(14);
                c.drawText(shape==Shape.BACK?"B":"A",12,17,pen);
            }
        } else {
            pen.setStyle(Paint.Style.FILL);
            tint(0xffd7f6ee);
            c.drawCircle(12,12,12,pen);
            c.scale(.72f,.72f,12,12);
            tint(PocketStyle.ACCENT);
            pen.setStyle(Paint.Style.STROKE);
            pen.setStrokeWidth(1.9f);
            mark(c);
        }
        c.restoreToCount(save);
    }

    private void mark(Canvas c) {
        switch(shape) {
            case APPS -> {
                for (int x=3;x<=14;x+=11) for (int y=3;y<=14;y+=11)
                    c.drawRoundRect(x,y,x+7,y+7,1.5f,1.5f,pen);
            }
            case CARTRIDGE -> {
                c.drawRoundRect(3,2,21,22,3,3,pen);
                c.drawRoundRect(6,5,18,14,1,1,pen);
                for(int x=7;x<=17;x+=5)c.drawLine(x,18,x,21,pen);
            }
            case HOME -> {
                c.drawLine(2,11,12,3,pen);
                c.drawLine(12,3,22,11,pen);
                c.drawLine(5,12,5,21,pen);
                c.drawLine(5,21,19,21,pen);
                c.drawLine(19,21,19,12,pen);
                c.drawLine(12,21,12,16,pen);
            }
            case DEVICE, LOWER -> {
                c.drawRoundRect(3,2,21,10,2,2,pen);
                if (shape==Shape.LOWER) pen.setStyle(Paint.Style.FILL);
                c.drawRoundRect(4,14,20,22,2,2,pen);
            }
            case KEYBOARD -> {
                c.drawRoundRect(1.5f,4,22.5f,20,3,3,pen);
                for(int i=5;i<=20;i+=5) for(int j=8;j<13;j+=4) c.drawPoint(i,j,pen);
                c.drawLine(8,16,16,16,pen);
            }
            case BUTTONS -> {
                c.drawRoundRect(2,5,22,19,5,5,pen);
                c.drawLine(5,12,11,12,pen);
                c.drawLine(8,9,8,15,pen);
                c.drawCircle(15,13,1,pen);
                c.drawCircle(18,10,1,pen);
            }
            case MOON -> c.drawPath(moon,pen);
            case EQ -> {
                for(int i=0;i<LEVELS.length;i++) c.drawLine(i*5+2,12-LEVELS[i],i*5+2,12+LEVELS[i],pen);
            }
            case TIMER -> {
                c.drawCircle(12,12,9,pen);
                c.drawLine(12,12,12,6,pen);
                c.drawLine(12,12,16,14,pen);
            }
            case SWITCH -> {
                c.drawLine(4,8,20,8,pen);
                c.drawLine(20,8,16,4,pen);
                c.drawLine(20,16,4,16,pen);
                c.drawLine(4,16,8,20,pen);
            }
            case TYPING -> {
                c.drawLine(4,5,20,5,pen);
                c.drawLine(12,5,12,19,pen);
                c.drawLine(9,19,15,19,pen);
            }
            case VOLUME -> {
                c.drawRoundRect(3,9,8,15,1,1,pen);
                c.drawLine(8,9,13,5,pen);
                c.drawLine(13,5,13,19,pen);
                c.drawLine(13,19,8,15,pen);
                c.drawArc(9,5,21,19,-49,98,false,pen);
            }
            case HEADSET -> {
                c.drawArc(3,4,21,22,180,180,false,pen);
                c.drawRoundRect(3,13,8,20,2,2,pen);
                c.drawRoundRect(16,13,21,20,2,2,pen);
            }
            case BLUETOOTH -> {
                c.drawLine(6,6,17,17,pen);
                c.drawLine(17,17,11,22,pen);
                c.drawLine(11,22,11,2,pen);
                c.drawLine(11,2,17,7,pen);
                c.drawLine(17,7,6,18,pen);
            }
            case TV -> {
                c.drawRoundRect(2,5,22,17,2,2,pen);
                c.drawLine(12,17,12,20,pen);
                c.drawLine(8,20,16,20,pen);
            }
            case USB -> {
                c.drawRoundRect(5,9,19,17,2,2,pen);
                c.drawLine(9,4,9,9,pen);
                c.drawLine(15,4,15,9,pen);
                c.drawLine(12,17,12,21,pen);
            }
            case PAUSE -> {
                pen.setStrokeWidth(4);
                c.drawLine(8,5,8,19,pen);
                c.drawLine(16,5,16,19,pen);
            }
            case ACCESS -> {
                c.drawCircle(12,5,2,pen);
                c.drawLine(4,9,20,9,pen);
                c.drawLine(12,9,12,14,pen);
                c.drawLine(12,14,7,21,pen);
                c.drawLine(12,14,17,21,pen);
            }
        }
    }

    @Override public void setAlpha(int alpha) {opacity=alpha;invalidateSelf();}
    @Override public void setColorFilter(ColorFilter f) {pen.setColorFilter(f);invalidateSelf();}
    @Override public int getOpacity() {return PixelFormat.TRANSLUCENT;}
}

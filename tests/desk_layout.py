"""Exercise the production sizing policy and draw native setup marks against a recording Canvas."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess

src=Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
panel=(src/'LaunchPanel.java').read_text()
policy=panel[panel.index('    static final class PanelSize'):panel.index('    private final TextView detail;')]
assert 'rail.setVisibility(GONE);' in panel and 'rail.setVisibility(VISIBLE);' in panel
assert panel.count('mark(')==6
assert "fit(MeasureSpec.getSize(widthSpec), MeasureSpec.getSize(heightSpec))" in panel
assert "item.setMarginStart(size.wide ? dp(28) : 0)" in panel
assert "button.setCompoundDrawablesRelative(null,null,null,null)" in panel
layout=(src/'DeskLayout.java').read_text()
glyph=(src/'DeskGlyph.java').read_text()
desk=(src/'RecoveryDesk.java').read_text()
assert 'setCompoundDrawablesRelative(mark,null,select,null)' in desk
assert 'setMinHeight(dp(layout.tileHeight))' in desk
assert 'setMinHeight(dp(layout.itemHeight))' in desk
assert 'if (page<0) home(Math.max(0,focused));' in desk
assert 'host::showDisplayReport' in desk
stubs="""package dev.thor.home;
class PocketStyle {static int ACCENT, ON_ACCENT, MUTED;}
class android {static class R {static class attr {static int state_focused=1,state_pressed=2;}}}
class PixelFormat {static int TRANSLUCENT;}
class ColorFilter {}
class Typeface {static Typeface DEFAULT_BOLD;}
class Rect {
    int left,top,w,h;
    int width(){return w;}
    int height(){return h;}
}
abstract class Drawable {
    Rect bounds=new Rect();
    void setBounds(int x,int y,int w,int h){bounds.w=w;bounds.h=h;}
    Rect getBounds(){return bounds;}
    void invalidateSelf(){}
    abstract boolean isStateful();
    abstract boolean onStateChange(int[] state);
    abstract void draw(Canvas c);
    abstract void setAlpha(int a);
    abstract void setColorFilter(ColorFilter f);
    abstract int getOpacity();
}
class Path {
    void moveTo(float x,float y){}
    void cubicTo(float... points){}
}
class Paint {
    enum Style {FILL,STROKE}
    enum Align {CENTER}
    enum Cap {ROUND}
    enum Join {ROUND}
    static final int ANTI_ALIAS_FLAG=1;
    Paint(int flag){}
    void setStrokeCap(Cap c){}
    void setStrokeJoin(Join j){}
    void setColor(int c){}
    void setAlpha(int a){}
    void setStyle(Style s){}
    void setStrokeWidth(float w){}
    void setTypeface(Typeface t){}
    void setTextAlign(Align a){}
    void setTextSize(float s){}
    void setColorFilter(ColorFilter f){}
}
class Canvas {
    int saves, lines, circles, marks;
    String label="";
    int save(){return ++saves;}
    void restoreToCount(int i){assert saves--==i;}
    void translate(float x,float y){}
    void scale(float... args){assert args[0]>0 && args[1]>0;}
    void drawText(String s,float x,float y,Paint p){label=s;}
    void drawLine(float a,float b,float c,float d,Paint p){lines++;marks++;}
    void drawCircle(float x,float y,float r,Paint p){circles++;marks++;}
    void drawPoint(float x,float y,Paint p){marks++;}
    void drawArc(float l,float t,float r,float b,float a,float m,boolean center,Paint p){marks++;}
    void drawRoundRect(float l,float t,float r,float b,float x,float y,Paint p){marks++;}
    void drawPath(Path path,Paint p){assert path!=null;marks++;}
}
"""
body="""
class Test {
    static Canvas draw(DeskGlyph mark,int... attributes){
        Canvas c=new Canvas();
        mark.onStateChange(attributes);
        mark.draw(c);
        assert c.saves==0;
        return c;
    }
    public static void main(String[] args){
        int cases=0;
        for(int w:new int[]{280,320,424,568,620,660,800,1080,1240,1920}){
            for(int h:new int[]{180,240,300,384,400,480,540,720,1080}){
                for(float f:new float[]{.85f,1,1.1f,1.25f,1.5f,2}){
                    DeskLayout s=new DeskLayout(w,h,f);
                    int row=(w-2*s.gutter)/(s.paired?2:1)-2*s.gap;
                    int textSpace=row-(s.roomy?34:22);
                    int gap=s.roomy?14:9;
                    if(s.markers) textSpace-=s.icon+gap;
                    if(s.hints) textSpace-=24+gap;
                    assert textSpace>=150 : textSpace;
                    assert s.tileHeight>=s.itemHeight && s.itemHeight>=56;
                    if(s.paired) assert w>=568*Math.max(f,1);
                    if(w==800 && h==480 && f==1){
                        assert s.paired && s.hints && s.markers && s.title>16;
                        int taken=2*s.tileHeight+s.itemHeight+6*s.gap;
                        assert taken>=380 && taken<=400;
                    }
                    cases++;
                }
            }
        }
        for(int w:new int[]{220,320,480,600,650,800,960,1240,1920,3840})
            for(int h:new int[]{240,320,380,480,720,1080,2160})
                for(float scale:new float[]{1f,1.25f,1.6f,2f}){
                    PanelSize size=new PanelSize(w,h,scale);
                    assert size.width + 28 + (size.wide?286:0)<=w;
                    assert size.keyHeight>=48;
                    if(size.marks)assert size.width>=276*scale;
                    if(w==800&&h==480&&scale==1)assert size.wide&&size.marks;
                }
        for(DeskGlyph.Shape shape:DeskGlyph.Shape.values()){
            DeskGlyph g=new DeskGlyph(shape,36);
            Canvas c=draw(g);
            if(shape==DeskGlyph.Shape.SELECT){
                assert c.lines==2 && c.label.isEmpty() && g.isStateful();
                assert draw(g,1).label.equals("A");
                assert draw(g,2).label.equals("A");
                assert draw(g).label.isEmpty();
            } else if(shape==DeskGlyph.Shape.BACK) assert c.label.equals("B");
            else assert c.circles>=1 && c.marks>=2 : shape;
        }
        assert DeskGlyph.forRow("keyboard.lower")==DeskGlyph.Shape.LOWER;
        assert DeskGlyph.forRow("sleep.60")==DeskGlyph.Shape.TIMER;
        assert DeskGlyph.forRow("audio.usb")==DeskGlyph.Shape.USB;
        assert DeskGlyph.forRow("audio.hdmi")==DeskGlyph.Shape.TV;
        System.out.println("PASS "+cases+" layout policies, "+DeskGlyph.Shape.values().length+
            " native glyphs, selection, release and Back");
    }
}
"""
with TemporaryDirectory() as tmp:
    package='dev.thor.home'
    java=Path(tmp,'Test.java')
    java.write_text(stubs+layout[layout.index('final class DeskLayout'):]+
                    glyph[glyph.index('final class DeskGlyph'):]+policy.replace('static final class PanelSize','final class PanelSize')+body)
    subprocess.run(['javac','--release','17','-d',tmp,java],check=True)
    subprocess.run(['java','-ea','-cp',tmp,package+'.Test'],check=True)

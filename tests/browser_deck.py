"""Exercise the actual lower browser controller with synthetic touches and a local sink."""
from pathlib import Path
import re
import subprocess
import tempfile

src = Path(__file__).resolve().parents[1] / "app/src/main/java/dev/thor/home"
production = "\n".join((src / f"{name}.java").read_text()
                       for name in ("BrowserDeck", "BrowserPadMotion"))
code = re.sub(r"(?m)^(?:package dev[\w.]+|import android\.[\w.]+);\s*", "", production)
stubs = """
import java.util.*;
import java.util.function.Consumer;
record MotionEvent(int getActionMasked, float getX, float getY, int getPointerCount, float second) {
    static final int ACTION_DOWN=0,ACTION_UP=1,ACTION_MOVE=2,ACTION_CANCEL=3,ACTION_POINTER_DOWN=5,ACTION_POINTER_UP=6;
    float getY(int i){assert i==1 && getPointerCount==2;return second;}
}
record KeyEvent(String key) {}
class Context {
    static final int MODE_PRIVATE=0;
    SharedPreferences getSharedPreferences(String key,int mode){
        assert key.equals("cartigan_keyboard") && mode==MODE_PRIVATE;
        return new SharedPreferences();
    }
}
class SharedPreferences {
    int getInt(String k,int n){return n;}
    boolean getBoolean(String k,boolean b){return b;}
}
class ViewConfiguration { static ViewConfiguration get(Context c){return new ViewConfiguration();} int getScaledTouchSlop(){return 5;} }
class View {
    static final int VISIBLE=0,GONE=8;
    boolean attached=true,pressed;
    int visibility;
    Context c;
    View(Context c){this.c=c;} Context getContext(){return c;}
    View getResources(){return this;} View getDisplayMetrics(){return this;} float density=1;
    void setBackground(int n){} void setClickable(boolean b){} void setFocusable(boolean b){}
    void setVisibility(int v){visibility=v;} int getVisibility(){return visibility;}
    boolean isShown(){return visibility==VISIBLE;} boolean isAttachedToWindow(){return attached;}
    void setContentDescription(String s){} void setPressed(boolean b){pressed=b;}
    int getWidth(){return 400;} int getHeight(){return 300;}
    void setPadding(int l,int t,int r,int b){}
    protected void onSizeChanged(int w,int h,int oldW,int oldH){}
    protected void onDraw(Canvas c){} protected void onDetachedFromWindow(){}
    public boolean onTouchEvent(MotionEvent e){return false;} public boolean performClick(){return false;}
    public void onInitializeAccessibilityNodeInfo(AccessibilityNodeInfo n){}
    public boolean performAccessibilityAction(int a,Bundle b){return false;}
}
class KeyDeck extends View {
    final Consumer<String> type;
    KeyDeck(Context c,int accent,boolean dark,int theme,Consumer<String> type){super(c);this.type=type;}
    void reset(boolean numeric){assert !numeric;}
    boolean handle(KeyEvent e){if(e.key()==null)return false;type.accept(e.key());return true;}
}
class LinearLayout extends View {
    static final int VERTICAL=1;
    List<View> children=new ArrayList<>();
    LinearLayout(Context c){super(c);}
    static class LayoutParams {int topMargin;LayoutParams(int w,int h,float wt){} void setMarginStart(int n){}}
    void setOrientation(int n){} void setMotionEventSplittingEnabled(boolean b){assert !b;}
    void setSaveFromParentEnabled(boolean b){assert !b;}
    void addView(View v,int w,int h){children.add(v);} void addView(View v,LayoutParams p){children.add(v);}
    int getChildCount(){return children.size();}
}
class Button extends View {
    Consumer<View> click;String label;
    Button(Context c,Object a,int n){super(c);}
    void setText(String s){label=s;} void setAllCaps(boolean b){} void setTextColor(int n){}
    void setTypeface(int n){} void setGravity(int n){} void setSingleLine(){}
    void setAutoSizeTextTypeUniformWithConfiguration(int a,int b,int c,int d){}
    void setOnClickListener(Consumer<View> action){click=action;}
}
class Bundle {}
class AccessibilityNodeInfo {
    static final int ACTION_SCROLL_FORWARD=1,ACTION_SCROLL_BACKWARD=2;
    static class AccessibilityAction extends AccessibilityNodeInfo{}
    void setScrollable(boolean b){} void addAction(int a){}
}
class PocketStyle {
    static final int ACCENT=0,INK=1,MUTED=2;
    static int background(){return 0;} static int button(Context c){return 0;} static int tile(Context c){return 0;}
}
class NativeType {static int round(Context c){return 0;}}
class TypedValue {static final int COMPLEX_UNIT_SP=1;}
class Gravity {static final int CENTER=1;}
class Paint {
    static final int ANTI_ALIAS_FLAG=1;
    static class Align {static final int CENTER=1;} static class Cap {static final int ROUND=1;}
    Paint(int n){} void setTypeface(int n){} void setTextAlign(int n){} void setStrokeCap(int n){}
    void setColor(int n){} void setStrokeWidth(float f){} void setTextSize(float f){}
}
class Path {void rewind(){} void moveTo(float x,float y){} void lineTo(float x,float y){} void close(){}}
class Canvas {
    void drawRoundRect(float x,float y,float a,float b,float w,float h,Paint p){}
    void drawLine(float x,float y,float a,float b,Paint p){} void drawCircle(float x,float y,float r,Paint p){}
    int save(){return 0;} void translate(float x,float y){} void scale(float x,float y){}
    void drawPath(Path path,Paint p){} void restoreToCount(int n){} void drawText(String s,float x,float y,Paint p){}
}
"""
cases = """
class Test extends Motion implements BrowserDeck.Target {
    float x,y,dy;
    int clicks,locations,backs;
    String text="";
    BrowserDeck deck=new BrowserDeck(new Context(),this);
    View pad=deck.children.get(1);
    public void tap(){clicks++;}
    public void move(float dx,float dy){x+=dx;y+=dy;}
    public void scroll(float delta){dy+=delta;}
    public void key(String token){text+=token;}
    public void location(){locations++;}
    public void back(){backs++;}
    void touch(int action,float px,float py){pad.onTouchEvent(new MotionEvent(action,px,py,1,0));}
    void pair(int action,float y1,float y2){pad.onTouchEvent(new MotionEvent(action,24,y1,2,y2));}
    void press(int i){
        Button b=(Button)((LinearLayout)deck.children.get(0)).children.get(i);
        b.click.accept(b);
    }
    void run(){
        pad.onSizeChanged(400,300,0,0);
        touch(DOWN,15,15);touch(MOVE,17,16);touch(UP,18,17);assert clicks==1 && x==0;
        touch(DOWN,20,30);touch(MOVE,40,38);touch(UP,41,40);assert x==21 && y==10 && clicks==1;
        touch(DOWN,80,40);touch(UP,98,20);assert x==39 && y==-10 && clicks==1;
        touch(DOWN,380,60);touch(MOVE,370,32);touch(UP,360,30);assert dy==30 && x==39 && clicks==1;
        touch(DOWN,30,45);pair(SECOND,45,85);pair(MOVE,30,80);assert dy==40;
        pair(LIFT,30,80);touch(MOVE,20,95);touch(UP,20,95);assert y==-10 && clicks==1 && !pad.pressed;
        touch(DOWN,32,49);touch(CANCEL,32,49);touch(UP,32,49);assert clicks==1;
        touch(DOWN,42,51);pair(SECOND,42,90);pair(CANCEL,45,95);touch(UP,1,1);assert clicks==1;
        assert pad.performAccessibilityAction(1,null) && dy==160;
        assert pad.performAccessibilityAction(2,null) && dy==40;
        assert !deck.handleKey(new KeyEvent("g"));
        press(0);press(1);assert backs==1 && locations==1;
        touch(DOWN,15,20);press(2);assert !pad.isShown() && !pad.pressed;
        assert !deck.handleKey(new KeyEvent(null));
        assert deck.handleKey(new KeyEvent("g")) && text.equals("g");
        assert deck.handleKey(new KeyEvent("@switch")) && pad.isShown();
        touch(UP,15,20);assert clicks==1;
        deck.showKeyboard();deck.showKeyboard();
        assert deck.children.size()==3 && deck.handleKey(new KeyEvent("@hide")) && pad.isShown();
        ((KeyDeck)deck.children.get(2)).type.accept("late");assert text.equals("g");
        touch(DOWN,35,45);pad.onDetachedFromWindow();touch(UP,35,45);assert clicks==1;
        deck.attached=false;press(1);assert locations==1;
    }
    public static void main(String[] args){new Test().run();}
}
class Motion {
    static final int DOWN=0,UP=1,MOVE=2,CANCEL=3,SECOND=5,LIFT=6;
}
"""
with tempfile.TemporaryDirectory() as tmp:
    file = Path(tmp) / "Test.java"
    file.write_text(stubs + code + cases)
    subprocess.run(["javac", "--release", "17", file], check=True)
    subprocess.run(["java", "-ea", "-cp", tmp, "Test"], check=True)
print("PASS browser pad, scroll strip, paired scroll, cancellation, mode changes and key dispatch")

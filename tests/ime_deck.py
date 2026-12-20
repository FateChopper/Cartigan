"""Offline behavioral checks for the native key deck. Uses only synthetic input."""
from pathlib import Path
import re
import subprocess
import tempfile

here = Path(__file__).resolve()
source = here.parents[1] / "app/src/main/java/dev/thor/home/KeyDeck.java"
if not source.exists():
    source = here.with_name("KeyDeck.java")
deck = source.read_text()
for banned in ("InputConnection", "Clipboard", "SharedPreferences", "getText(", "android.util.Log", "WebView"):
    assert banned not in deck, banned
# Run the complete class with small view and event doubles under a standard JDK.
deck = re.sub(r"(?m)^(?:package dev[\w.]+|import (?:static )?android\.[\w.*]+);\s*", "", deck)
doubles = """
record KeyEvent(int getKeyCode,int getAction,int getRepeatCount,int getDeviceId,long getDownTime,boolean isCanceled) {}
record MotionEvent(int getActionMasked) { static final int ACTION_DOWN=0,ACTION_UP=1,ACTION_CANCEL=3; }
class Context {}
class Build { static class VERSION { static int SDK_INT=29; } }
class DisplayMetrics {int widthPixels,heightPixels;float density=1;}
class View {
    static final int ACTION_DOWN=0,ACTION_UP=1,KEYCODE_DPAD_UP=19,KEYCODE_DPAD_DOWN=20,
        KEYCODE_DPAD_LEFT=21,KEYCODE_DPAD_RIGHT=22,KEYCODE_DPAD_CENTER=23,KEYCODE_BUTTON_A=96,
        KEYCODE_BUTTON_B=97,KEYCODE_BUTTON_X=99,KEYCODE_BUTTON_Y=100,KEYCODE_BUTTON_L1=102,
        KEYCODE_BUTTON_R1=103,KEYCODE_BUTTON_L2=104,KEYCODE_BUTTON_R2=105,KEYCODE_BUTTON_START=108,
        KEYCODE_BUTTON_SELECT=109, KEYCODE_BUTTON_THUMBL=106, KEYCODE_BUTTON_THUMBR=107;
    boolean attached=true,shown=true,pressed;
    static final int VISIBLE=0, GONE=8;
    int visibility;
    void setVisibility(int value){visibility=value;}
    int getVisibility(){return visibility;}
    void requestLayout(){}
    int l,t,r,b;
    String label;
    Consumer<View> click;
    java.util.function.Predicate<View> hold;
    View(Context context){}
    int getWidth(){return r-l;}
    int getHeight(){return b-t;}
    boolean isAttachedToWindow(){return attached;}
    boolean isShown(){return shown;}
    void setPressed(boolean value){pressed=value;}
    boolean isPressed(){return pressed;}
    void setOnClickListener(Consumer<View> action){click=action;}
    void setLongClickable(boolean value){assert value==(hold!=null);}
    void setOnLongClickListener(java.util.function.Predicate<View> action){hold=action;}
    boolean onTouchEvent(MotionEvent event){pressed=event.getActionMasked()==0;return true;}
    void setContentDescription(String value){label=value;}
    CharSequence getAccessibilityClassName(){return "";}
    void setSoundEffectsEnabled(boolean value){}
    void setHapticFeedbackEnabled(boolean value){}
    void invalidate(){}
    void measure(int w,int h){r=w;b=h;}
    void layout(int x,int y,int right,int bottom){l=x;t=y;r=right;b=bottom;}
    void onDraw(Canvas c){}
}
class ViewGroup extends View {
    static final int IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS=1,
        IMPORTANT_FOR_CONTENT_CAPTURE_NO_EXCLUDE_DESCENDANTS=1;
    static class MeasureSpec {
        static final int EXACTLY=1;
        static int makeMeasureSpec(int n,int mode){return n;}
    }
    final DisplayMetrics dm=new DisplayMetrics();
    final java.util.List<View> children=new java.util.ArrayList<>();
    Runnable scheduled;
    ViewGroup(Context context){super(context);}
    void addView(View v){children.add(v);}
    void setWillNotDraw(boolean v){}
    int panel; void setBackgroundColor(int color){panel=color;}
    void setSaveEnabled(boolean v){assert !v;}
    void setSaveFromParentEnabled(boolean v){assert !v;}
    void setImportantForAutofill(int v){}
    void setImportantForContentCapture(int v){assert Build.VERSION.SDK_INT>=30;}
    void cancelPendingInputEvents(){}
    void postDelayed(Runnable r,int delay){assert delay>0;scheduled=r;}
    void removeCallbacks(Runnable r){if(r==scheduled)scheduled=null;}
    ViewGroup getResources(){return this;}
    DisplayMetrics getDisplayMetrics(){return dm;}
    int resolveSize(int size,int spec){return spec==0 ? size : spec;}
    void setMeasuredDimension(int w,int h){r=w;b=h;}
    void onLayout(boolean changed,int l,int t,int r,int b){}
    void onMeasure(int w,int h){}
    void onDetachedFromWindow(){attached=false;}
}
class Color {
    static final int WHITE=-1, BLACK=0xff000000;
    static int red(int c){return c>>16&255;}
    static int green(int c){return c>>8&255;}
    static int blue(int c){return c&255;}
    static int rgb(int r,int g,int b){return 0xff000000|r<<16|g<<8|b;}
    static double channel(int c){double x=c/255.;return x<.04045?x/12.92:Math.pow((x+.055)/1.055,2.4);}
    static float luminance(int c){return (float)(.2126*channel(red(c))+.7152*channel(green(c))+.0722*channel(blue(c)));}
}
class Canvas {
    void save(){} void restore(){} void scale(float x,float y){} void translate(float x,float y){}
    void drawRoundRect(float l,float t,float r,float b,float rx,float ry,Paint p){assert r>l&&b>t;}
    void drawPath(Path path,Paint p){}
    void drawLine(float x,float y,float a,float b,Paint p){assert a>x && b>y;}
    void drawCircle(float x,float y,float r,Paint p){assert r>0;}
    void drawText(String label,float x,float y,Paint p){
        assert x*2>=p.measureText(label)-.05 && y>=-p.ascent() && !label.startsWith("@delete");
    }
}
class Path {void reset(){} void moveTo(float x,float y){} void lineTo(float x,float y){} void close(){}}
class Paint {
    float size;
    enum Align {CENTER}
    static final int ANTI_ALIAS_FLAG=1;
    Paint(int flags){}
    void setTypeface(Typeface face){} void setTextAlign(Align a){} void setColor(int c){}
    void setTextSize(float value){size=value;}
    void setStrokeWidth(float width){assert width>0;}
    float measureText(String s){return s.length()*size*.64f;}
    float ascent(){return size*-.8f;} float descent(){return size*.2f;}
}
class Typeface {static final int NORMAL=0;static Typeface create(String name,int style){return new Typeface();}}
"""
checks = """
class DeckChecks {
    final java.util.List<String> sent=new java.util.ArrayList<>();
    final KeyDeck d = new KeyDeck(new Context(),0xff007e71,false,0,sent::add);
    View at(int i){return d.children.get(i);}
    void tap(int i){at(i).click.accept(at(i));}
    boolean event(int code,int action,int repeats,int device,boolean cancel){
        return d.handle(new KeyEvent(code,action,repeats,device,21,cancel));
    }
    void down(int code){assert event(code,0,0,3,false);}
    void up(int code){assert event(code,1,0,3,false);}
    void key(int code){down(code);up(code);}
    void expect(String... expected){assert sent.equals(java.util.List.of(expected)):sent;sent.clear();}
    void rowChecks(){
        String[] left={"1","4","7","@switch"};
        String[] right={"@delete","@left","@right","@enter"};
        int paths=0;
        for(String marks:new String[]{"","-+",".,","-+.,","+*#,","/-:."}){
            for(int row=0;row<4;row++){
                d.reset(marks);
                for(int n=0;n<row;n++)key(20);
                key(21);key(22);key(96);
                expect(left[row]);
                paths++;
                for(int n=0;n<3;n++)key(22);
                key(22);key(21);key(96);
                expect(right[row]);
                paths++;
            }
        }
        for(String marks:new String[]{"-+",".,"}){
            // The second half stays aligned across both separator choices.
            d.reset(marks);
            key(20);key(21);key(96);key(20);key(96);key(22);key(96);
            expect(marks.substring(0,1),marks.substring(1),"@switch");

            // Moving with A held suppresses the old action without changing rows.
            d.reset(marks);
            key(20);key(21);down(96);assert at(10).isPressed();
            key(22);up(96);assert !at(10).isPressed();
            key(96);expect("4");

            // Tapping a separator directly forgets the previous D-pad entry.
            key(21);down(96);tap(10);up(96);
            key(22);key(96);
            expect(marks.substring(0,1),"1");
            key(20);key(21);tap(11);key(22);key(96);
            expect(marks.substring(1),"7");

            // A released press must not cross an editor or PIN transition.
            key(20);key(21);down(96);d.reset("");up(96);
            key(96);expect("1");
            d.reset(marks);key(20);key(21);down(96);
            d.editor("Done",false,false);up(96);key(22);key(96);
            expect("1");
        }
        System.out.println("PASS "+paths+" horizontal keypad returns, merged rows, held input, touch and editor replacement");
    }
    void numbers(){
        rowChecks();
        int[] pad={0,1,2,29,3,4,5,42,6,7,8,44,45,9,46,39};
        String[] output={"1","2","3","@delete","4","5","6","@left",
                "7","8","9","@right","@switch","0","@hide","@enter"};
        int checks=0;
        for(String marks:new String[]{"","-+",".,","-+.,","+*#,","/-:."}){
            d.reset(marks);
            d.editor("Next",true,true);
            assert at(39).label.equals("Next, Start");
            key(96);key(22);key(96);key(20);key(96);key(20);key(96);key(20);key(96);
            expect("1","2","5","8","0");
            key(106);key(107);key(108);key(99);key(97);
            expect("@previous","@next","@enter","@delete","@hide");
            key(100);key(109);key(104);key(105);tap(30);tap(40);tap(41);tap(43);
            expect();
            for(int i=0;i<pad.length;i++){
                assert at(pad[i]).getVisibility()==0;
                tap(pad[i]);
                expect(output[i]);
            }
            d.reset(marks);
            key(21);
            if(marks.isEmpty()){
                key(96);key(22);key(96);expect("@delete","1");
            }else{
                for(int i=0;i<marks.length();i++){
                    key(96);expect(marks.substring(i,i+1));key(20);
                }
                key(22);key(96);expect("1");
                for(int i=0;i<marks.length();i++){
                    tap(10+i);expect(marks.substring(i,i+1));
                }
            }
            for(int[] size:new int[][]{{320,240},{424,369},{1240,1080},{1920,1080},{1080,1920}})
            for(boolean compact:new boolean[]{false,true}){
                d.dm.widthPixels=size[0];d.dm.heightPixels=size[1];d.dm.density=size[0]>600?2.5f:1;
                d.onMeasure(size[0],compact?0:size[1]);
                d.onLayout(true,0,0,d.getWidth(),d.getHeight());
                java.util.List<View> visible=new java.util.ArrayList<>();
                for(View v:d.children){
                    if(v.getVisibility()!=0) continue;
                    assert v.l>=0 && v.t>=0 && v.r<=d.getWidth() && v.b<=d.getHeight();
                    assert v.getWidth()>=60 && v.getHeight()>=30;
                    for(View o:visible) assert v.l>=o.r || v.r<=o.l || v.b<=o.t || v.t>=o.b;
                    visible.add(v);v.onDraw(new Canvas());
                }
                assert visible.size()==16+marks.length();
                checks++;
            }
            d.reset(marks);down(96);d.reset(false);up(96);expect();
            for(View key:d.children)assert key.getVisibility()==0;
            key(96);expect("q");
        }
        System.out.println("PASS "+checks+" numeric layouts, separators, PIN, cursor, D-pad wrap and editor reset");
    }

    void input(){
        KeyDeck notebook = new KeyDeck(new Context(),0xff007e71,false,0,sent::add);
        notebook.touchOnly();
        notebook.editor("Done",false,false);
        assert notebook.children.get(39).label.equals("Done");
        assert notebook.children.get(45).label.equals(",");
        numbers();
        assert d.children.size()==47;
        for(int i:new int[]{33,20,13,14,32,29,6,39})tap(i);
        expect("c","a","r","t","x","@delete","7","@enter");
        tap(30);tap(11);tap(11);tap(41);tap(20);tap(30);tap(20);
        tap(40);tap(11);tap(30);tap(0);tap(30);tap(43);tap(45);tap(46);
        expect("W","w","α","Α","@","ά"," ","@switch","@hide");
        d.reset(false);tap(40);tap(0);tap(14);tap(15);tap(19);tap(31);
        expect("1","/","+",".",",");
        d.reset(false);
        // D-pad transitions between ten letters and seven variable-width controls.
        key(96);key(22);key(104);key(96);key(96);key(100);key(102);key(103);key(108);key(97);
        expect("q","W","w"," ","@left","@right","@enter","@hide");
        key(19);key(19);key(96);key(23);key(109);key(20);key(20);key(23);
        expect("_");
        for(int code:new int[]{4,24,25,29,66,67})assert !event(code,0,0,3,false);
        d.reset(false);
        assert !event(106,0,0,3,false) && !event(107,0,0,3,false);
        d.editor("Search",true,true);
        assert at(39).label.equals("Search, Start");
        assert at(42).label.contains("L3") && at(44).label.contains("R3");
        down(106);event(106,0,1,3,false);up(106);
        key(107);key(102);key(103);key(108);
        expect("@previous","@next","@left","@right","@enter");
        assert at(42).hold.test(at(42)) && at(44).hold.test(at(44));
        expect("@previous","@next");
        down(106);event(106,1,0,3,true);down(107);event(107,1,0,1,false);
        down(107);d.editor("Done",true,false);
        assert !event(107,1,0,3,false) && at(44).hold==null;
        d.reset(false);
        assert at(42).hold==null && at(39).label.equals("Enter, Start");
        expect();
        up(96);down(96);up(23);down(96);event(96,1,0,1,false);
        down(96);event(96,1,0,3,true);down(96);key(21);up(96);
        down(96);d.reset(false);up(96);expect();
        down(99);event(99,0,1,3,false);up(99);expect("@delete","@delete");
        View del=at(29);del.onTouchEvent(new MotionEvent(0));assert del.hold.test(del);
        assert d.scheduled!=null; d.scheduled.run(); del.onTouchEvent(new MotionEvent(3));
        assert d.scheduled==null;
        expect("@delete","@delete");
        d.shown=false; assert !event(96,0,0,3,false);tap(10);expect();
        d.shown=true;down(96);d.onDetachedFromWindow();assert !event(96,1,0,3,false);tap(39);expect();
    }
    void layout(){
        int checks=0;
        for(int[] size:new int[][]{{320,240},{424,369},{1240,1080},{1920,1080},{1080,1920}})
        for(boolean compact:new boolean[]{false,true})
        for(boolean dark:new boolean[]{false,true})
        for(int theme:new int[]{0,1,2,3})
        for(int tone:new int[]{0xff000000,0xffffffff,0xff007e71}){
            KeyDeck deck=new KeyDeck(new Context(),tone,dark,theme,s-> {throw new AssertionError();});
            if (theme==1) assert deck.panel==0xffe4f5f4;
            if (theme==2) assert deck.panel==0xff112435;
            if (theme==3) assert deck.panel==Color.BLACK;
            deck.dm.widthPixels=size[0];deck.dm.heightPixels=size[1];deck.dm.density=size[0]>600?2.5f:1;
            deck.onMeasure(size[0],compact?0:size[1]);
            deck.onLayout(true,0,0,deck.getWidth(),deck.getHeight());
            assert compact ? deck.getHeight()<size[1]*.6f : deck.getHeight()==size[1];
            deck.editor("Search",true,true);
            Canvas canvas=new Canvas();deck.onDraw(canvas);
            int previous=0;
            for(View v:deck.children){
                assert v.l>=0 && v.t>=0 && v.r<=deck.getWidth() && v.b<=deck.getHeight();
                assert v.getWidth()>=28 && v.getHeight()>=24 && !v.label.isEmpty();
                for(int j=0;j<previous;j++){
                    View o=deck.children.get(j);
                    assert v.l>=o.r || v.r<=o.l || v.b<=o.t || v.t>=o.b;
                }
                v.onDraw(canvas);v.setPressed(true);v.onDraw(canvas);v.setPressed(false);
                previous++;
            }
            checks++;
        }
        System.out.println("PASS "+checks+" key deck sizes and themes, Greek, symbols, touch, repeat, D-pad and lifecycle guards");
    }
    public static void main(String[] args){DeckChecks suite=new DeckChecks();suite.input();suite.layout();}
}
"""
with tempfile.TemporaryDirectory() as tmp:
    path = Path(tmp) / 'DeckChecks.java'
    path.write_text(deck + doubles + checks)
    subprocess.run(['javac', '--release', '17', '-d', tmp, path], check=True)
    subprocess.run(['java', '-ea', '-classpath', tmp, 'DeckChecks'], check=True)

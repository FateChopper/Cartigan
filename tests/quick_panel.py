"""Host view mocks only. From project root, run python3 tests/quick_panel.py with JDK 17."""
from pathlib import Path
import tempfile, subprocess

source=Path(__file__).resolve().parents[1]/"app/src/main/java/dev/thor/home/CompanionIdle.java"
body="final class CompanionIdle"+source.read_text().split("final class CompanionIdle",1)[1]
body=body.replace("android.util.TypedValue.COMPLEX_UNIT_SP","2")
body=body.replace("android.graphics.Typeface.DEFAULT_BOLD","1")
stub="""import java.util.function.BooleanSupplier;
class android {
    static class content { static class Intent {} }
    static class R {static class attr {static final int state_selected=1;}}
}
class NativeType { static int round(Context c){return 1;} }
class PlayNotes extends View {
    String notebook;
    Runnable back;
    PlayNotes(Context c,BooleanSupplier active,Runnable back){super(c);this.back=back;}
    void open(String key,int accent,boolean dark){notebook=key;setVisibility(VISIBLE);}
    void cancelDelete(){}
    void close(){notebook=null;setVisibility(GONE);}
}
class ManualStore {
    static String linked;
    static int calls;
    static String uri(Context c, String key) {
        calls++;
        return key.equals(linked) ? "content://books/example.pdf" : null;
    }
}
class PlayManual extends View {
    String key;
    BooleanSupplier active;
    Runnable back;
    int opens, closes;
    PlayManual(Context c,BooleanSupplier active,Runnable back){
        super(c);this.active=active;this.back=back;setVisibility(GONE);
    }
    void open(String key,int accent,boolean dark){
        opens++;this.key=key;setVisibility(VISIBLE);
    }
    void close(){closes++;key=null;setVisibility(GONE);}
}
class PlayApps extends View {
    PlayApps(Context c,java.util.function.Predicate<android.content.Intent> launch){super(c);}
    void style(int i,int j){}
    void close(){setVisibility(GONE);}
    void showApps(){setVisibility(VISIBLE);}
}
class View {
    static final int IMPORTANT_FOR_ACCESSIBILITY_NO=2,VISIBLE=0,INVISIBLE=4,GONE=8;
    boolean enabled=true;void setEnabled(boolean value){enabled=value;}
    Context context; View(Context c){context=c;} Context getContext(){return context;}
    class Resources {
        float density=context.density;
        int widthPixels=context.width, heightPixels=context.height;
        Resources getDisplayMetrics(){return this;}
    }
    Resources getResources(){return new Resources();}
    boolean chosen; void setSelected(boolean flag){chosen=flag;}
    int vis; int getVisibility(){return vis;} void setVisibility(int v){vis=v;}
    float alpha=1; float getAlpha(){return alpha;} void setAlpha(float a){alpha=a;}
    void setImportantForAccessibility(int n){} void setBackgroundColor(int c){ground=c;}
    int ground; float tx,ty;
    void setTranslationX(float x){tx=x;} void setTranslationY(float y){ty=y;}
    int getChildCount(){return children.size();} View getChildAt(int i){return children.get(i);}
    void onVisibilityChanged(View v,int visibility){}
    View parent; Object params;
    boolean isShown(){return vis==VISIBLE && (parent==null||parent.isShown());}
    int getWindowVisibility(){return VISIBLE;}
    float elevation;void setElevation(float n){elevation=n;}
    void setOutlineProvider(Object o){}
    Object background;void setBackground(Object o){background=o;}
    static class MeasureSpec{
        static final int EXACTLY=1;
        static int makeMeasureSpec(int size,int mode){return size;}
    }
    int measuredWidth; void onMeasure(int w,int h){measuredWidth=w;}
    int resolveSize(int size,int limit){return Math.min(size,limit);}
    int getHeight(){return 48;}
    void onDraw(Canvas c){}
    class Anim {Anim alpha(float a){alpha=a;return this;}Anim translationX(float x){tx=x;return this;}Anim setDuration(long ms){duration=ms;return this;}void cancel(){}void start(){}}
    Anim animate(){return new Anim();} long duration;
    long delayMs;Runnable action;
    void postDelayed(Runnable r,long ms){
        if(action!=null)throw new AssertionError("Duplicate timer");
        action=r; delayMs=ms;
    }
    void removeCallbacks(Runnable r){if(action==r)action=null;}
    int touches,lastAction,cleared;
    void cancelPendingInputEvents(){cleared++;}
    boolean dispatchTouchEvent(MotionEvent e){touches++;lastAction=e.action;return true;}
    boolean dispatchHoverEvent(MotionEvent e){return true;}
    void onWindowVisibilityChanged(int v){}
    void onDetachedFromWindow(){}
    int paddingX,paddingY;
    void setPadding(int a,int b,int c,int d){paddingX=a+c;paddingY=b+d;}
    java.util.List<View> children=new java.util.ArrayList<>();
    void addView(View c,int a,int b){addView(c,null);}
    void addView(View c,Object p){c.parent=this;c.params=p;children.add(c);}
}
class FrameLayout extends View {
    FrameLayout(Context c){super(c);}
    static class LayoutParams {
        int width,height,gravity,bottom,top,sides;
        LayoutParams(int w,int h,int g){width=w;height=h;gravity=g;}
        void setMargins(int l,int t,int r,int b){assert l==r;top=t;bottom=b;sides=l+r;}
    }
}
class LinearLayout extends View {
    static final int VERTICAL=1; void setClickable(boolean b){}void setFocusable(boolean b){assert !b;}void setOrientation(int n){}
    LinearLayout(Context c){super(c);} void setGravity(int n){}
    static class LayoutParams {
        int marginX,marginY;
        LayoutParams(int a,int b,float c){}
        void setMargins(int a,int b,int c,int d){marginX=a+c;marginY=b+d;}
    }
}
class Button extends View{
    void setAllCaps(boolean caps){assert !caps;}
    void setTypeface(int i){}void setGravity(int n){}
    Button(Context c,Object attrs,int style){super(c);}
    String text;int ink;void setText(String t){text=t;}void setTextColor(int n){ink=n;}
    void setTextColor(ColorStateList list){ink=list.ink;}
    void setFocusable(boolean b){assert !b;}void setMaxLines(int n){}
    void setAutoSizeTextTypeUniformWithConfiguration(int a,int b,int c,int d){}
    java.util.function.Consumer<View> click;void setOnClickListener(java.util.function.Consumer<View> listener){click=listener;}
}
class GradientDrawable {
    enum Orientation { TOP_BOTTOM }
    GradientDrawable(Orientation mode,int[] colors){for(int c:colors)assert (c>>>24)==255;}
    void setCornerRadius(int n){}void setStroke(int a,int b){}
}
class ColorStateList {
    int ink;
    ColorStateList(){}
    ColorStateList(int[][] states,int[] colors){ink=colors[1];}
    static ColorStateList valueOf(int color){return new ColorStateList();}
}
class StateListDrawable {void addState(int[] state,GradientDrawable fill){}}
record RippleDrawable(ColorStateList touch,Object shape,Object mask){}
class Gravity {static final int BOTTOM=1,CENTER_HORIZONTAL=2,LEFT=4,CENTER_VERTICAL=8,CENTER=10;}
class Color {
    static final int BLACK=0xff000000;
    static int red(int n){return n>>>16&255;}static int green(int n){return n>>>8&255;}
    static int blue(int n){return n&255;}static int rgb(int r,int g,int b){return BLACK|r<<16|g<<8|b;}
}
class Paint {
    static final int ANTI_ALIAS_FLAG=1;
    enum Style {STROKE} enum Cap {ROUND}
    Paint(int flags){}void setStyle(Style s){}void setStrokeWidth(int n){}void setStrokeCap(Cap cap){}
    void setColor(int n){}
}
class Canvas {
    int depth,marks;
    void save(){depth++;}void restore(){depth--;}
    void translate(float x,float y){}void scale(float x,float y){}void rotate(float n,float x,float y){}
    void drawPoint(float x,float y,Paint p){marks++;}
    void drawCircle(float x,float y,float r,Paint p){marks++;}
    void drawLine(float x,float y,float a,float b,Paint p){marks++;}
    void drawRoundRect(float x,float y,float w,float h,float a,float b,Paint p){marks++;}
}
class MotionEvent {
 static final int ACTION_DOWN=0,ACTION_UP=1,ACTION_MOVE=2,ACTION_CANCEL=3;
 int action, x, y, count=1;
 long start;
 MotionEvent at(long time){start=time;return this;}
 long getDownTime(){return start;}
 MotionEvent(int a){action=a;}
 MotionEvent(int a,int x,int y){action=a;this.x=x;this.y=y;}
 int getActionMasked(){return action;}
 int getX(){return x;} int getY(){return y;}
 int getPointerCount(){return count;}
 static MotionEvent obtain(MotionEvent e){return new MotionEvent(e.action);}
 void setAction(int a){action=a;} void recycle(){}
}
class AccessibilityManager {boolean explore;boolean isTouchExplorationEnabled(){return explore;}}
class Context {
    int width=480,height=418;
    float density=1;
    AccessibilityManager am=new AccessibilityManager();
    AccessibilityManager getSystemService(Class<?> c){return am;}
}
"""
test="""class Test {
 static boolean enabled=true,labels=true,dismissed;
 static int passed;
 static void check(boolean v){if(!v)throw new AssertionError("Check "+(passed+1));passed++;}
 static void icon(Button key){
     Canvas c=new Canvas();key.onDraw(c);check(c.depth==0&&c.marks>0);
 }
 static void compactControls(int width,int height,float density){
    Context c=new Context();
    c.width=Math.round(width*density);c.height=Math.round(height*density);c.density=density;
    var cp=new CompanionIdle(new View(c),()->true,()->true,()->{},()->{},intent->true);
    cp.start(true,true,15,5,0,"compact",false);
    View dock=cp.getChildAt(1),panel=cp.getChildAt(2);
    Button quick=(Button)dock.getChildAt(2);
    ManualStore.linked="compact";
    quick.click.accept(quick);
    FrameLayout.LayoutParams bar=(FrameLayout.LayoutParams)dock.params;
    FrameLayout.LayoutParams sheet=(FrameLayout.LayoutParams)panel.params;
    check(sheet.bottom==cp.controlHeight() && sheet.bottom>bar.height+bar.bottom);
    check(bar.height>=Math.round(48*density) && panel.isShown());
    for(View row:panel.children)for(View button:row.children){
        var cell=(LinearLayout.LayoutParams)button.params;
        int heightPx=(c.height-sheet.top-sheet.bottom-panel.paddingY)/3-cell.marginY;
        int widthPx=(c.width-sheet.sides-panel.paddingX)/2-cell.marginX-button.paddingX;
        check(button.isShown() && heightPx>=Math.round(40*density)-1);
        check(widthPx>=Math.round(72*density)-1);
    }
    cp.stop();
 }
 public static void main(String[] args){
 Context c=new Context();
 var cp=new CompanionIdle(new View(c),()->enabled,()->labels,()->labels=!labels,()->dismissed=true,intent->true);
 var notes=(PlayNotes)cp.children.get(4);
 var mask=cp.children.get(5);
 var dock=cp.children.get(1);
 var apps=cp.children.get(3);
 Button open=(Button)dock.children.get(2);
 Button playing=(Button)dock.children.get(1);
 Button browse=(Button)dock.children.get(0);
 var panel=cp.children.get(2);
 Button details=(Button)panel.children.get(1).children.get(0);
 Button light=(Button)panel.children.get(1).children.get(1);
 Button back=(Button)panel.children.get(2).children.get(0);
 Button dismiss=(Button)panel.children.get(2).children.get(1);
 View row=panel.children.get(0);
 Button notebook=(Button)row.children.get(0),guide=(Button)row.children.get(1);
 cp.style(0xffffffff,false);
 check(open.background instanceof RippleDrawable && panel.background instanceof GradientDrawable);
 int ink=open.ink;
 cp.style(0xff000000,true);check(open.ink!=ink);
 var pos=(FrameLayout.LayoutParams)dock.params;
 check(pos.width==-1 && pos.height>=48 && pos.bottom==14 && pos.gravity==3);
 check(mask.elevation>panel.elevation&&mask.elevation>dock.elevation&&mask.elevation>apps.elevation);
 check(((FrameLayout.LayoutParams)panel.params).bottom==66);
 check(((FrameLayout.LayoutParams)apps.params).bottom==66);
 check(mask.alpha==0&&cp.action==null&&cp.controlHeight()==0);
 cp.start(true,true,15,45,0,null,false);check(cp.action!=null&&cp.delayMs==45000);
 cp.action.run();check(mask.alpha==.85f&&mask.duration==850);
 cp.dispatchTouchEvent(new MotionEvent(0));check(mask.alpha==0&&cp.action==null&&cp.touches==0);
 cp.dispatchTouchEvent(new MotionEvent(1));check(cp.action!=null&&cp.touches==0);
 cp.dispatchTouchEvent(new MotionEvent(0));check(cp.action==null&&cp.touches==1);
 cp.dispatchTouchEvent(new MotionEvent(3));check(cp.action!=null&&cp.touches==2);
 check(open.text.equals("Quick") && playing.text.equals("Now playing") && browse.text.equals("Apps")&&dock.vis==0&&panel.vis==8);
 check(details.text.equals("Artwork")&&dismiss.text.equals("Hide panel"));
 for(Button key:new Button[]{details,light,back,dismiss})icon(key);
 open.click.accept(open);check(panel.vis==0&&open.chosen&&dock.vis==0&&cp.controlHeight()==66);
 back.click.accept(back);check(panel.vis==8&&dock.vis==0&&cp.controlHeight()==66);
 open.click.accept(open);details.click.accept(details);check(!labels&&dock.vis==0);
 check(details.text.equals("Details"));icon(details);
 open.click.accept(open);cp.action.run();check(panel.vis==8&&dock.vis==0);
 cp.dispatchTouchEvent(new MotionEvent(0));cp.dispatchTouchEvent(new MotionEvent(1));
 open.click.accept(open);
 light.click.accept(light);check(cp.action==null&&mask.alpha==0&&light.text.equals("Auto dim"));icon(light);
 light.click.accept(light);check(cp.action!=null&&light.text.equals("Stay bright"));
 enabled=false;dismiss.click.accept(dismiss);check(!dismissed);enabled=true;
 dismiss.click.accept(dismiss);check(dismissed);
 cp.start(false,true,5,30,0,null,false);open.click.accept(open);check(panel.vis==8&&dock.vis==8);
 check(cp.delayMs==30000);
 cp.action.run();check(mask.alpha==.95f&&cp.delayMs==20000&&cp.controlHeight()==0);
 cp.start(true,true,22,120,0,null,false);cp.action.run();check(mask.alpha==.8f&&cp.controlHeight()==66);
 cp.onWindowVisibilityChanged(View.GONE);check(mask.alpha==0&&cp.action==null);
 cp.onWindowVisibilityChanged(View.VISIBLE);check(cp.action!=null);
 c.am.explore=true;cp.action.run();check(mask.alpha==0);c.am.explore=false;
 cp.start(true,true,15,5,0,null,false);enabled=false;cp.action.run();check(!cp.inSession()&&mask.alpha==0);
 enabled=true;cp.start(true,false,15,45,0,null,false);check(cp.action==null&&light.vis==8);
 cp.start(true,true,15,45,0,null,false);cp.action.run();cp.onDetachedFromWindow();check(mask.alpha==0&&cp.action==null&&!cp.inSession());
 cp.start(true,true,15,45,0,null,false);cp.action.run();cp.dispatchHoverEvent(new MotionEvent(0));check(mask.alpha==0&&cp.action!=null);
 cp.start(true,true,15,5,0,null,false);
 browse.click.accept(browse);
 cp.onWindowVisibilityChanged(View.GONE);
 check(apps.vis==8 && cp.showingArt() && cp.action==null);
 cp.onWindowVisibilityChanged(View.VISIBLE);
 check(playing.chosen && cp.showingArt());
 browse.click.accept(browse);check(apps.vis==0 && browse.chosen && panel.vis==8);
 open.click.accept(open);check(apps.vis==8 && open.chosen && panel.vis==0);
 playing.click.accept(playing);check(cp.showingArt() && playing.chosen && panel.vis==8);
 for(int direction:new int[]{1,-1}){
     cp.dispatchTouchEvent(new MotionEvent(0,100,100));
     cp.dispatchTouchEvent(new MotionEvent(2,100+50*direction,105));
     cp.dispatchTouchEvent(new MotionEvent(1,100+120*direction,105));
     check(!cp.showingArt() && (direction==1 ? apps.vis==0 : panel.vis==0));
     cp.dispatchTouchEvent(new MotionEvent(0,100,100));
     cp.dispatchTouchEvent(new MotionEvent(1,100-80*direction,100));
     check(cp.showingArt() && dock.vis==0);
 }
 cp.dispatchTouchEvent(new MotionEvent(0,100,100));
 cp.dispatchTouchEvent(new MotionEvent(2,102,160));
 cp.dispatchTouchEvent(new MotionEvent(1,200,162));
 check(cp.showingArt());
 browse.click.accept(browse);cp.action.run();check(cp.dimmed() && apps.vis==8 && cp.showingArt());
 cp.dispatchTouchEvent(new MotionEvent(0,0,0));
 cp.dispatchTouchEvent(new MotionEvent(1,100,0));
 check(!cp.dimmed() && cp.showingArt());
 int[] changes={0};
 cp.configureMotion(true,()->changes[0]++);
 cp.start(true,true,15,5,0,null,false);
 check(cp.motionAllowed() && cp.delayMs==5000 && !cp.dimmed());
 cp.action.run();
 check(cp.dimmed() && changes[0]==1 && mask.duration==850);
 mask.alpha=0; // The first frame of the fade has not reached the compositor.
 int before=cp.touches;
 cp.dispatchTouchEvent(new MotionEvent(0));
 cp.dispatchTouchEvent(new MotionEvent(1));
 check(!cp.dimmed() && cp.touches==before && changes[0]==2 && cp.delayMs==5000);
 cp.configureMotion(false,()->changes[0]++);
 mask.duration=0;
 cp.action.run();
 check(!cp.motionAllowed() && cp.dimmed() && mask.alpha==.85f && mask.duration==0);
 cp.stop();
 check(!cp.dimmed() && mask.alpha==0 && cp.action==null);
 // One full dim cycle with animations disabled. The veil and black backing never shift.
 var art=cp.children.get(0);
 cp.start(true,true,15,5,0,null,false);
 check(cp.ground==Color.BLACK && art.tx==0 && art.ty==0);
 int x=0,y=0,sumX=0,sumY=0;
 for(int step=1;step<=120;step++){
     cp.action.run();
     check(cp.dimmed() && cp.delayMs==20000 && mask.alpha==.85f);
     check(mask.tx==0 && mask.ty==0 && art.tx==dock.tx && art.ty==dock.ty &&
           art.tx==panel.tx && art.ty==panel.ty);
     check(Math.abs(art.tx-x)==1 && Math.abs(art.ty-y)==1);
     x=(int)art.tx; y=(int)art.ty;
     check(Math.abs(x)<=6 && Math.abs(y)<=5);
     if(step==1)check(x==1 && y==1);
     if(step==6)check(x==6 && y==4);
     if(step==15)check(x==-3 && y==-5);
     if(step==18)check(x==-6 && y==-2);
     if(step==25)check(x==1 && y==5);
     sumX+=x;sumY+=y;
 }
 check(x==0 && y==0 && sumX==0 && sumY==0);
 cp.action.run();check(art.tx==1 && art.ty==1);
 Runnable stale=cp.action;
 before=cp.touches;
 cp.dispatchTouchEvent(new MotionEvent(0));
 check(art.tx==0 && art.ty==0 && dock.tx==0 && dock.ty==0 && cp.action==null);
 cp.dispatchTouchEvent(new MotionEvent(1));
 stale.run();
 check(cp.touches==before && !cp.dimmed() && cp.delayMs==5000 && cp.action!=null && art.tx==0);
 cp.action.run();check(art.tx==1 && art.ty==1);
 cp.vis=View.GONE;cp.onVisibilityChanged(cp,View.GONE);
 check(cp.action==null && !cp.dimmed() && art.tx==0 && art.ty==0);
 cp.vis=View.VISIBLE;cp.onVisibilityChanged(cp,View.VISIBLE);
 cp.action.run();check(art.tx==1 && art.ty==1);
 cp.onWindowVisibilityChanged(View.GONE);check(cp.action==null && art.tx==0 && art.ty==0);
 cp.onWindowVisibilityChanged(View.VISIBLE);cp.action.run();
 cp.start(false,true,15,5,0,null,false);check(art.tx==0 && art.ty==0 && cp.delayMs==5000);
 cp.action.run();check(art.tx==1 && art.ty==1 && dock.vis==View.GONE);
 cp.onDetachedFromWindow();check(art.tx==0 && art.ty==0 && cp.action==null);
 cp.start(true,true,15,5,0,null,false);cp.action.run();enabled=false;cp.action.run();
 check(!cp.inSession() && cp.action==null && art.tx==0 && art.ty==0);
 enabled=true;cp.start(true,true,15,5,0,null,false);open.click.accept(open);light.click.accept(light);
 stale.run();check(art.tx==0 && art.ty==0 && cp.action==null && !cp.dimmed());
 enabled=true;
 for (int n:new int[]{1,3,5,15}) {
    cp.start(true,true,15,5,n,null,false);
    cp.action.run();
    for(int tick=0;tick<n*3;tick++){
       check(mask.alpha==.85f && cp.dimmed() && !cp.blackedOut() && cp.delayMs==20000);
       cp.action.run();
    }
    check(mask.alpha==1 && cp.dimmed() && cp.blackedOut() && cp.action==null);
    before=cp.touches;
    cp.dispatchTouchEvent(new MotionEvent(0));
    cp.dispatchTouchEvent(new MotionEvent(1));
    check(cp.touches==before && mask.alpha==0 && !cp.dimmed() && !cp.blackedOut() && art.tx==0 && art.ty==0);
    check(cp.delayMs==5000 && cp.action!=null);
    cp.stop();
 }
 // Loss of a held touch cannot keep the display bright after resume.
 for(boolean window:new boolean[]{true,false}){
    cp.start(true,true,15,5,0,null,false);
    cp.dispatchTouchEvent(new MotionEvent(0));
    int afterPress=cp.touches;
    if(window)cp.onWindowVisibilityChanged(View.GONE);
    else cp.onVisibilityChanged(cp,View.GONE);
    check(cp.action==null);
    if(window)cp.onWindowVisibilityChanged(View.VISIBLE);
    else cp.onVisibilityChanged(cp,View.VISIBLE);
    check(cp.action!=null && cp.delayMs==5000);
    cp.action.run();
    check(cp.dimmed());
    cp.dispatchTouchEvent(new MotionEvent(1,120,0));
    check(cp.touches==afterPress && cp.dimmed() && cp.showingArt());
    cp.dispatchTouchEvent(new MotionEvent(0));
    cp.dispatchTouchEvent(new MotionEvent(1));
    check(!cp.dimmed() && cp.touches==afterPress && cp.action!=null);
    cp.stop();
 }
 cp.start(true,true,15,5,2,null,false);
 for(int i=0;i<12;i++)cp.action.run();
 check(mask.alpha==.85f && cp.action!=null);
 cp.stop();
 for(int value:new int[]{3,5,8,10,12,15,18,20}){
    cp.start(true,true,value,5,1,null,false);
    check(mask.alpha==0 && cp.delayMs==5000);
    cp.action.run();
    check(Math.abs(mask.alpha-(1f-value/100f))<.0001f && cp.dimmed() && cp.delayMs==20000);
    cp.stop();
 }
 cp.start(true,true,15,5,0,"title-a",true);
 check(cp.blackedOut() && cp.dimmed() && mask.alpha==1 && cp.action==null);
 cp.dispatchTouchEvent(new MotionEvent(0));cp.dispatchTouchEvent(new MotionEvent(1));
 check(!cp.dimmed() && mask.alpha==0 && cp.delayMs==5000);
 open.click.accept(open);notebook.click.accept(notebook);
 check(notes.vis==0 && dock.vis==8 && panel.vis==8 && notes.notebook.equals("title-a"));
 cp.action.run();
 check(mask.alpha==1 && notes.vis==0);
 cp.dispatchTouchEvent(new MotionEvent(0));cp.dispatchTouchEvent(new MotionEvent(1));
 check(mask.alpha==0 && notes.vis==0);
 notes.back.run();check(notes.vis==8 && panel.vis==0 && dock.vis==0);
 notebook.click.accept(notebook);cp.stop();check(notes.vis==8 && notes.notebook==null);
 cp.start(true,true,15,5,0,null,false);
 check(notebook.vis==8 && mask.alpha==0 && !cp.dimmed());
 cp.stop();
 // Manuals only appear for a linked game. Never open a picker during play.
 cp.start(true,true,15,5,0,null,false);
 int reads=ManualStore.calls;
 open.click.accept(open);
 check(row.vis==8 && guide.vis==8 && ManualStore.calls==reads);
 cp.start(true,true,15,5,0,"title-b",false);
 ManualStore.linked="title-b";
 check(ManualStore.calls==reads && cp.getChildCount()==6);
 Object face=open.background;
 panel.duration=0;
 open.click.accept(open);
 check(row.vis==0 && guide.vis==0 && notebook.vis==0 && panel.duration==0);
 check(guide.text.equals("Game manual") && notebook.text.equals("Game notes"));
 check(!art.enabled && art.vis==0 && panel.alpha==1f && panel.tx==0);
 icon(guide);
 ManualStore.linked=null;
 guide.click.accept(guide);
 check(cp.getChildCount()==6 && guide.vis==8 && panel.vis==0);
 ManualStore.linked="title-b";
 back.click.accept(back);open.click.accept(open);guide.click.accept(guide);
 PlayManual book=(PlayManual)cp.getChildAt(6);
 check(book.active.getAsBoolean() && book.key.equals("title-b") && book.vis==0 && book.opens==1);
 check(art.vis==4 && !cp.showingArt() && mask.elevation>book.elevation && dock.vis==8 && panel.vis==8);
 cp.dispatchTouchEvent(new MotionEvent(0,5,80));cp.dispatchTouchEvent(new MotionEvent(1,160,80));
 check(book.active.getAsBoolean() && book.closes==0);
 cp.action.run();
 check(cp.dimmed() && book.vis==0 && !book.active.getAsBoolean() && book.tx==1 && mask.tx==0);
 before=cp.touches;
 cp.dispatchTouchEvent(new MotionEvent(0));cp.dispatchTouchEvent(new MotionEvent(1));
 check(cp.touches==before && book.active.getAsBoolean() && book.tx==0 && book.opens==1);
 book.back.run();
 check(book.vis==8 && book.key==null && book.closes==1 && dock.vis==0 && panel.vis==0);
 check(open.chosen && open.background==face && panel.duration==0);
 cp.configureMotion(true,()->{});
 back.click.accept(back);open.click.accept(open);
 check(panel.duration==155 && open.background==face && panel.alpha==1f && panel.tx==0);
 guide.click.accept(guide);
 cp.onWindowVisibilityChanged(View.GONE);
 check(book.closes==2 && cp.showingArt() && art.enabled && art.vis==0 && cp.action==null);
 cp.onWindowVisibilityChanged(View.VISIBLE);
 cp.start(true,false,15,5,0,"title-b",true);
 cp.dispatchTouchEvent(new MotionEvent(0));cp.dispatchTouchEvent(new MotionEvent(1));
 open.click.accept(open);guide.click.accept(guide);
 cp.action.run();
 check(cp.blackedOut() && mask.alpha==1 && book.vis==0 && cp.action==null);
 cp.start(true,true,15,5,0,"title-c",false);
 check(book.closes==3 && book.key==null && book.vis==8 && art.vis==0 && art.enabled);
 open.click.accept(open);
 check(notebook.vis==0 && row.vis==0 && guide.vis==8 && !book.active.getAsBoolean());
 cp.start(false,true,15,5,0,"title-b",false);
 check(guide.vis==8 && panel.vis==8 && dock.vis==8 && !book.active.getAsBoolean());
 cp.stop();
 // A late release from a previous game must never activate the new session.
 cp.start(true,true,15,5,0,"old",false);
 cp.dispatchTouchEvent(new MotionEvent(0).at(21));
 before=cp.touches;
 int cleared=cp.cleared;
 cp.start(true,true,15,5,0,"new",false);
 cp.dispatchTouchEvent(new MotionEvent(1,160,0).at(21));
 check(cp.cleared>cleared && cp.touches==before && cp.showingArt() && cp.action!=null);
 cp.dispatchTouchEvent(new MotionEvent(0,140,50).at(25));
 cp.dispatchTouchEvent(new MotionEvent(1,10,50).at(21));
 check(cp.showingArt() && cp.action==null);
 cp.dispatchTouchEvent(new MotionEvent(1,10,50).at(25));
 check(panel.isShown() && cp.action!=null);
 // Android may synthesize a cancellation with a fresh timestamp.
 cp.dispatchTouchEvent(new MotionEvent(0).at(26));
 cp.dispatchTouchEvent(new MotionEvent(3).at(35));
 check(cp.action!=null && cp.lastAction==MotionEvent.ACTION_CANCEL && panel.isShown());
 // A second finger must cancel the Quick, Apps or artwork press even after
 // a vertical scroll. A split release cannot hide the panel or open a tile.
 for(Button tab:new Button[]{open,browse,playing}){
    tab.click.accept(tab);
    cp.dispatchTouchEvent(new MotionEvent(0,40,40));
    cp.dispatchTouchEvent(new MotionEvent(2,42,80));
    MotionEvent pair=new MotionEvent(5,42,80);pair.count=2;
    cp.dispatchTouchEvent(pair);
    check(cp.lastAction==MotionEvent.ACTION_CANCEL);
    before=cp.touches;
    cp.dispatchTouchEvent(new MotionEvent(1,140,42));
    check(cp.touches==before && tab.chosen && cp.action!=null);
 }
 for(int i=0;i<60;i++){
    open.click.accept(open);
    notebook.click.accept(notebook);
    check(notes.isShown() && !panel.isShown() && !dock.isShown());
    cp.dispatchTouchEvent(new MotionEvent(0,40,40));
    MotionEvent pair=new MotionEvent(5,45,43);pair.count=2;
    cp.dispatchTouchEvent(pair);
    check(cp.lastAction==5);
    cp.dispatchTouchEvent(new MotionEvent(1,162,45));
    check(notes.isShown() && cp.action!=null);
    cp.action.run();
    before=cp.touches;
    cp.dispatchTouchEvent(new MotionEvent(0,40,40));
    cp.dispatchTouchEvent(pair);
    cp.dispatchTouchEvent(new MotionEvent(1,162,45));
    check(cp.touches==before && notes.isShown() && !cp.dimmed());
    notes.back.run();
    check(panel.isShown() && open.chosen);
    back.click.accept(back);
    check(cp.showingArt() && cp.action!=null);
 }
 cp.stop();
 for(float density:new float[]{1,1.5f,2,3,4}){
    compactControls(240,192,density);
    compactControls(240,209,density);
    compactControls(280,244,density);
    compactControls(320,279,density);
 }
 System.out.println("CompanionIdle mock lifecycle checks: "+passed);
 }
}
"""
with tempfile.TemporaryDirectory() as work:
    Path(work,"Test.java").write_text(stub+body+test)
    subprocess.run(["javac","--release","17","Test.java"],cwd=work,check=True)
    subprocess.run(["java","-ea","Test"],cwd=work,check=True)

"""Compile exact LaunchPanel handlers with local View, input and focus doubles."""
import subprocess, tempfile
from pathlib import Path
root=Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
panel=(root/'LaunchPanel.java').read_text()
host=(root/'MainActivity.java').read_text()
assert 'pad.stick(e)' in host and 'cancelKey();' in panel
assert 'b.setOnKeyListener((v,key,event)->confirmKey(confirm,v,key,event))' in panel
source="""
class Base {boolean dispatchTouchEvent(Test.MotionEvent e){return true;}public static void main(String[] args){Test.main(args);}}
class Test extends Base {
 static final class InputDevice {static int SOURCE_CLASS_JOYSTICK=16;}
 static class MotionEvent {
  static final int ACTION_MOVE=2,ACTION_DOWN=0,ACTION_UP=1,ACTION_CANCEL=3,AXIS_X=0,AXIS_Y=1,AXIS_Z=2,AXIS_RZ=3,AXIS_HAT_X=4,AXIS_HAT_Y=5;
  int action=2; boolean pad=true; float[] axes=new float[6];
  MotionEvent(int axis,float value){axes[axis]=value;}
  int getAction(){return action;}int getActionMasked(){return action;}
  boolean isFromSource(int s){return pad&&s==16;}
  float getAxisValue(int a){return axes[a];}
 }
 record KeyEvent(int getAction,int getDeviceId,long getDownTime,boolean isCanceled){
   static final int KEYCODE_BUTTON_A=96, ACTION_DOWN=0,ACTION_UP=1;
   int getRepeatCount(){return getAction==2?1:0;}
 }
 class View {
  interface OnKeyListener {boolean onKey(View v,int code,KeyEvent event);}
  boolean pressed,shown=true,enabled=true;
  int clicks;
  boolean isShown(){return shown;}
  boolean isEnabled(){return enabled;}
  boolean isFocused(){return focus==this;}
  boolean hasFocus(){return isFocused();}
  void requestFocusFromTouch(){focus=this;}
  void setPressed(boolean b){pressed=b;}
  boolean isPressed(){return pressed;}
  void performClick(){clicks++;}
 }
 class Button extends View {}
 boolean nativeStartup=true;
"""+panel[panel.index('boolean canUseAyn()'):panel.index('void notice(String text)')]+"""
 boolean visible=true,window=true;
 boolean isShown(){return visible;} boolean hasWindowFocus(){return window;}
 Button apps=new Button(),library=new Button(),controls=new Button(),retry=new Button(),home=new Button();
 View focus;
 void axis(int a,float value){assert stick(new MotionEvent(a,value));}
 void press(int action,int device,long when){assert confirmKey(this::recoveryKey,focus,96,new KeyEvent(action,device,when,false));}
"""+host[host.index('private boolean recoveryKey('):host.index('private WebViewClient localClient(')]+panel[panel.index('void focusAction()'):panel.rindex('}')]+"""
 void run(){
   assert canUseAyn();
   nativeStartup=false;assert !canUseAyn();nativeStartup=true;
   focus=controls;press(0,7,200);assert !canUseAyn();clearPress();
   touching=true;assert !canUseAyn();clearPress();
   controls.shown=false;assert !canUseAyn();controls.shown=true;
   for(Button b:new Button[]{apps,library,controls,retry,home}){
       b.setPressed(true);assert !canUseAyn();b.setPressed(false);
   }
   assert canUseAyn();
   MotionEvent mouse=new MotionEvent(1,1);mouse.pad=false;
   assert !stick(mouse);
   window=false;assert !stick(new MotionEvent(1,1));window=true;
   visible=false;assert !stick(new MotionEvent(1,1));visible=true;
   retry.shown=false;
   for(int a:new int[]{1,3,5}){
    focus=null;axis(a,0);axis(a,.4f);assert focus==null;
    axis(a,1);assert focus==apps;
    for(int n=0;n<50;n++)axis(a,1);
    assert focus==apps;
    axis(a,0);axis(a,1);assert focus==library;
    axis(a,0);axis(a,1);assert focus==controls;
    axis(a,0);axis(a,1);assert focus==home;
    axis(a,0);axis(a,1);assert focus==home;
    axis(a,0);axis(a,-1);assert focus==controls;
    axis(a,0);axis(a-1,1);axis(a,1);assert focus==controls;
   }
   retry.shown=true;axis(1,0);axis(1,1);assert focus==retry;
   press(0,1,32);press(1,2,32);press(1,1,33);assert retry.clicks==0;
   axis(1,0);axis(1,1);press(1,1,32);assert focus==home&&home.clicks==0&&!retry.pressed;
   press(0,1,40);MotionEvent tap=new MotionEvent(0,0);tap.action=0;
   dispatchTouchEvent(tap);press(1,1,40);assert home.clicks==0;
   press(0,1,43);press(1,1,43);assert home.clicks==0;
   axis(1,0);axis(1,-1);assert focus==home;
   tap.action=3;dispatchTouchEvent(tap);
   press(0,1,41);clearPress();press(1,1,41);assert home.clicks==0;
   press(0,1,42);press(1,1,42);press(1,1,42);assert home.clicks==1;
   System.out.println("PASS native panel methods: both sticks and hat, no held repeat or focus wrap, hidden retry, wrong device and time, touch and focus cancellation, single activation");
 }
 public static void main(String[] args){new Test().run();}
}
"""
with tempfile.TemporaryDirectory() as d:
 p=Path(d)/'Test.java'
 p.write_text(source)
 subprocess.run(['java','-ea',p],check=True)

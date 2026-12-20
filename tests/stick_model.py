from pathlib import Path
import re

java=Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
navigator=(java/'PocketNavigator.java').read_text()
navigator=re.sub(r'^(package .*|import (?:static )?android\..*);$', '', navigator, flags=re.M)
navigator=navigator.replace('final class PocketNavigator {','final class PocketNavigator extends KeyEvent {')
navigator=re.sub(r'(?<!\.)\bAXIS_HAT_([XY])\b',r'MotionEvent.AXIS_HAT_\1',navigator)
controller_model=navigator+"""
class SystemClock {
    static long now=1000;
    static long uptimeMillis(){return now;}
}
class Looper {static Looper getMainLooper(){return null;}}
class Handler {
    Handler(Looper l){}
    static Runnable work;
    static long delay;
    void removeCallbacks(Runnable r){if(work==r)work=null;}
    void postDelayed(Runnable r,long ms){assert work==null;work=r;delay=ms;}
    static void tick(long ms){
        assert work!=null&&delay==ms;
        Runnable r=work;work=null;SystemClock.now+=ms;r.run();
    }
}
class InputDevice {
    static int SOURCE_CLASS_JOYSTICK=1;
    static boolean connected=true;
    static InputDevice getDevice(int id){return connected?new InputDevice():null;}
}
class KeyEvent {
    static final int KEYCODE_DPAD_UP=1,KEYCODE_DPAD_DOWN=2,KEYCODE_DPAD_LEFT=3,KEYCODE_DPAD_RIGHT=4,
        ACTION_DOWN=0,ACTION_UP=1;
    int key,action,repeats,device=7;
    long time=SystemClock.now;
    int getDeviceId(){return device;}
    int getKeyCode(){return key;}
    int getAction(){return action;}
    int getRepeatCount(){return repeats;}
    long getEventTime(){return time;}
    long getDownTime(){return time;}
}
class MotionEvent {
    static final int AXIS_X=0,AXIS_Y=1,AXIS_Z=2,AXIS_RZ=3,AXIS_HAT_X=4,AXIS_HAT_Y=5,
        ACTION_DOWN=0,ACTION_UP=1,ACTION_MOVE=2,ACTION_CANCEL=3;
    int action=ACTION_MOVE,id=7;
    boolean joystick=true;
    long time=SystemClock.now;
    float[] values=new float[6];
    boolean isFromSource(int source){return joystick;}
    float getAxisValue(int a){return values[a];}
    int getDeviceId(){return id;}
    int getActionMasked(){return action;}
    long getEventTime(){return time;}
}
"""

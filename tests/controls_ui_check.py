"""Check the native recovery controls, including callbacks dispatched without WebView."""
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from xml.etree import ElementTree

root = Path(sys.argv[1]).resolve() if len(sys.argv) == 2 else Path(__file__).resolve().parents[1]
main = root / "app/src/main"
java = main / "java/dev/thor/home"
android = "{http://schemas.android.com/apk/res/android}"


def verify_access():
    manifest = ElementTree.parse(main / "AndroidManifest.xml")
    app = manifest.find("application")
    services = {s.get(android+"name").split(".")[-1]: s for s in app.findall("service")}
    for key, permission in (("CartiganIme", "BIND_INPUT_METHOD"),
                            ("AynKeyService", "BIND_ACCESSIBILITY_SERVICE")):
        service = services[key]
        assert service.get(android+"exported") == "true", key
        assert service.get(android+"permission") == "android.permission."+permission, key
    access = ElementTree.parse(main / "res/xml/ayn_key_service.xml").getroot()
    assert access.get(android+"canRetrieveWindowContent") == "false"
    assert access.get(android+"canRequestFilterKeyEvents") == "true"
    assert not any("Recovery" in child.get(android+"name", "") for child in app)
    declared = {p.get(android+"name").split(".")[-1] for p in manifest.findall("uses-permission")}
    assert not declared.intersection({"SYSTEM_ALERT_WINDOW", "WRITE_SECURE_SETTINGS", "RECORD_AUDIO",
                                      "REQUEST_INSTALL_PACKAGES", "CAPTURE_AUDIO_OUTPUT"})
    for unit in ["RecoveryDesk", "RecoveryControls"]:
        source = (java / (unit + ".java")).read_text()
        for forbidden in ("addJavascriptInterface(", "evaluateJavascript(", "Settings.Secure.put",
                          "setInputMethod(", ".requestPermissions(", "Runtime.getRuntime("):
            assert forbidden not in source, (unit, forbidden)


def method(source, signature):
    """Keep production method bodies intact, including nested lambdas."""
    start = source.index(signature)
    depth = 0
    for i in range(source.index("{",start),len(source)):
        if source[i]=="{":
            depth += 1
        if source[i]=="}":
            depth -= 1
            if not depth:
                return source[start:i+1]
    raise AssertionError(signature)


stubs = """
import java.util.*;
class Base { boolean dispatchKeyEvent(Object event){return false;} }
class ControlsCheck extends Base {
    static class KeyEvent {
        static final int KEYCODE_BUTTON_A=96, KEYCODE_BUTTON_B=97, KEYCODE_DPAD_CENTER=23,
            KEYCODE_DPAD_UP=19, KEYCODE_DPAD_DOWN=20, KEYCODE_DPAD_LEFT=21,
            KEYCODE_DPAD_RIGHT=22, KEYCODE_ESCAPE=111, KEYCODE_ENTER=66, KEYCODE_BACK=4,
            ACTION_DOWN=0, ACTION_UP=1;
        final int action, key, repeat;
        final boolean cancelled;
        KeyEvent(int key, int action, int repeat, boolean cancelled) {
            this.action=action; this.key=key; this.repeat=repeat; this.cancelled=cancelled;
        }
        int getAction(){return action;}
        int getKeyCode(){return key;}
        int getRepeatCount(){return repeat;}
        boolean isCanceled(){return cancelled;}
    }
    static KeyEvent down(int key){return new KeyEvent(key,0,0,false);}
    static KeyEvent up(int key){return new KeyEvent(key,1,0,false);}
    static KeyEvent cancel(int key){return new KeyEvent(key,1,0,true);}
    static KeyEvent hold(int key){return new KeyEvent(key,0,1,false);}
    static class View {
        boolean pressed;
        int clicks;
        int direction; View adjacent; boolean attached=true, focused;
        boolean isAttachedToWindow(){return attached;}
        View focusSearch(int d){direction=d;return adjacent;}
        boolean requestFocusFromTouch(){focused=true;return true;}
        boolean isPressed(){return pressed;}
        void setPressed(boolean on){pressed=on;}
        boolean performClick(){clicks++;return true;}
    }
    boolean window=true;
    boolean hasWindowFocus(){return window;}
"""

launch = """
    void launchButtons(){
        View control=new View(), next=new View();
        int a=KeyEvent.KEYCODE_BUTTON_A;
        assert !recoveryKey(control,KeyEvent.KEYCODE_DPAD_DOWN,down(KeyEvent.KEYCODE_DPAD_DOWN));
        assert recoveryKey(control,a,up(a));
        assert recoveryKey(control,a,hold(a));
        assert recoveryKey(control,a,up(a));
        assert control.clicks==0;
        recoveryKey(control,a,down(a));
        recoveryKey(control,a,cancel(a));
        assert !control.pressed && control.clicks==0;
        recoveryKey(control,a,down(a));
        window=false;
        recoveryKey(control,a,up(a));
        window=true;
        assert !control.pressed && control.clicks==0;
        recoveryKey(control,a,down(a));
        for(int i=0;i<50;i++) recoveryKey(control,a,hold(a));
        assert control.clicks==0;
        recoveryKey(control,a,up(a));
        recoveryKey(control,a,up(a));
        recoveryKey(next,a,up(a));
        assert control.clicks==1 && next.clicks==0;
    }
"""

desk = """
    static class InputDevice {static int SOURCE_CLASS_JOYSTICK=16;}
    static class MotionEvent {
        static final int ACTION_MOVE=2, AXIS_X=0, AXIS_Y=1, AXIS_Z=2, AXIS_RZ=3, AXIS_HAT_X=4, AXIS_HAT_Y=5;
        float[] axes=new float[6];
        boolean joystick=true;
        int action=2;
        MotionEvent(int k,float v){axes[k]=v;}
        float getAxisValue(int axis){return axes[axis];}
        boolean isFromSource(int type){return joystick && type==16;}
        int getAction(){return action;}
    }
    static final int FOCUS_UP=33, FOCUS_DOWN=130, FOCUS_LEFT=17, FOCUS_RIGHT=66;
    ControlsCheck host=this;
    View focused, armed, back=new View();
    List<View> keys=new ArrayList<>(List.of(new View(),new View(),new View()));
    int pressed=-1, focusCalls, backs;
    boolean centered=true, confirming;
    void focus(int i){focused=keys.get(i);focusCalls++;}
    View findFocus(){return focused;}
    void back(){backs++;confirming=false;}
    void keyChecks(int code, boolean cancelKey){
        focus(0);
        View key=cancelKey?back:focused;
        key.clicks=0;
        assert dispatchKeyEvent(up(code)) && key.clicks==0;
        assert dispatchKeyEvent(hold(code)) && key.clicks==0;
        assert dispatchKeyEvent(up(code)) && key.clicks==0;
        assert dispatchKeyEvent(down(code)) && key.pressed;
        for(int i=0;i<50;i++)assert dispatchKeyEvent(hold(code));
        assert key.clicks==0;
        assert dispatchKeyEvent(up(code)) && !key.pressed && key.clicks==1;
        dispatchKeyEvent(up(code));
        dispatchKeyEvent(down(code));
        dispatchKeyEvent(cancel(code));
        assert !key.pressed && key.clicks==1;
        dispatchKeyEvent(down(code));
        window=false;
        dispatchKeyEvent(up(code));
        window=true;
        assert !key.pressed && key.clicks==1;
        dispatchKeyEvent(down(code));
        key.attached=false;
        dispatchKeyEvent(up(code));
        key.attached=true;
        assert !key.pressed && key.clicks==1;
        if(!cancelKey) {
            dispatchKeyEvent(down(code));
            focus(1);
            dispatchKeyEvent(up(code));
            assert key.clicks==1 && focused.clicks==0 && !key.pressed;
        }
        focus(0);
        dispatchKeyEvent(down(code));
        int count=backs;
        confirming=true;
        suspend();
        dispatchKeyEvent(up(code));
        assert !key.pressed && key.clicks==1 && backs==count+1;
    }
    void navigation(){
        for(int code:new int[]{96,66,23})keyChecks(code,false);
        for(int code:new int[]{97,4,111})keyChecks(code,true);
        for(int code:new int[]{19,20,21,22,24,25,99})assert !dispatchKeyEvent(down(code));
        MotionEvent e=new MotionEvent(0,1);
        e.joystick=false;
        assert !stick(e);
        e.joystick=true; e.action=1;
        assert !stick(e);
        focus(0);
        for(int axis=0;axis<6;axis++)for(int sign:new int[]{-1,1}){
            View target=keys.get(1);
            focused.adjacent=target;
            int expected=axis%2==0?(sign>0?66:17):(sign>0?130:33);
            assert stick(new MotionEvent(axis,0));
            assert stick(new MotionEvent(axis,.63f*sign)) && !target.focused;
            assert stick(new MotionEvent(axis,.8f*sign)) && target.focused;
            assert focused.direction==expected;
            target.focused=false;
            for(int i=0;i<100;i++)assert stick(new MotionEvent(axis,sign)) && !target.focused;
            assert stick(new MotionEvent(axis,.44f)) && stick(new MotionEvent(axis,sign)) && !target.focused;
            assert stick(new MotionEvent(axis,.2f)) && stick(new MotionEvent(axis,sign)) && target.focused;
            target.focused=false;
        }
        View outside=new View();
        focused.adjacent=outside;
        stick(new MotionEvent(0,0));
        stick(new MotionEvent(0,-1));
        assert !outside.focused;
        focused.adjacent=back;
        stick(new MotionEvent(0,0));
        stick(new MotionEvent(1,-1));
        assert back.focused;
        focused=null;
        stick(new MotionEvent(0,0));
        stick(new MotionEvent(1,1));
        assert focused==keys.get(0);
    }
    public static void main(String[] args){
        ControlsCheck ui=new ControlsCheck();
        ui.launchButtons();
        ui.navigation();
    }
}
"""


def verify_navigation():
    source = (java/'RecoveryDesk.java').read_text()
    activity = (java/'MainActivity.java').read_text()
    harness = stubs + method(activity,'private boolean recoveryKey(') + launch
    for signature in ('void disarm(', 'void suspend(', 'public boolean dispatchKeyEvent(',
                      'boolean stick(', 'private static float stronger('):
        harness += method(source, signature) + "\n"
    with TemporaryDirectory() as tmp:
        file = Path(tmp)/'ControlsCheck.java'
        file.write_text(harness+desk)
        subprocess.run(['javac','--release','17',str(file)],check=True)
        subprocess.run(['java','-ea','-cp',tmp,'ControlsCheck'],check=True)


verify_access()
verify_navigation()
print('PASS recovery controls permissions, six paired keys, hold, suspend, sticks and hat hysteresis')

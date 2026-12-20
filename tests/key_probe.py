"""Exercise the production button check, key routing and trigger path on a host JDK.
The Android framework is doubled. This cannot tell whether firmware forwards AYN.
"""
from pathlib import Path
import re
import subprocess
import tempfile

hardware = (Path(__file__).resolve().parents[1] /
            'app/src/main/java/dev/thor/home/Hardware.java').read_text()
# Run the real event handlers. Only Android's sparse container is replaced.
events = hardware[hardware.index('// Some gamepads'):].replace(
    'android.util.SparseArray<Trigger[]>', 'HashMap<Integer,Trigger[]>'
).replace('new android.util.SparseArray<>()', 'new HashMap<>()')
constants = ''.join(f'static final int {name}={i};\n'
                    for i, name in enumerate(sorted(set(re.findall(r'\bKEYCODE_\w+', events)) |
                                                        {'KEYCODE_HOME', 'KEYCODE_POWER', 'KEYCODE_BACK'}), 10))
java = """
import java.util.*;
import java.util.function.Consumer;
class KeyProbe {
""" + constants + """
    static final int ACTION_DOWN=0, ACTION_UP=1;
    static class InputDevice {
        static final int SOURCE_JOYSTICK=1;
        String getDescriptor(){return "test-controller";}
        static InputDevice getDevice(int id){return id==99?null:new InputDevice();}
    }
    static class InputEvent {
        InputDevice getDevice(){return new InputDevice();}
        int getDeviceId(){return 7;}
        long getEventTime(){return SystemClock.uptimeMillis();}
    }
    static class KeyEvent extends InputEvent {
        int code,action,count;
        KeyEvent(int c,int a,int n){code=c;action=a;count=n;}
        boolean isSystem(){return code==KEYCODE_HOME||code==KEYCODE_POWER||code==KEYCODE_BACK;}
        int getKeyCode(){return code;}
        int getAction(){return action;}
        int getScanCode(){return 373;}
        int getRepeatCount(){return count;}
    }
    static class MotionEvent extends InputEvent {
        static final int AXIS_LTRIGGER=1,AXIS_BRAKE=2,AXIS_RTRIGGER=3,AXIS_GAS=4,
            AXIS_HAT_X=5,AXIS_X=6,AXIS_Z=7,AXIS_HAT_Y=8,AXIS_Y=9,AXIS_RZ=10,ACTION_MOVE=2,ACTION_CANCEL=3;
        float left;
        MotionEvent(float v){left=v;}
        float getAxisValue(int axis){return (axis==AXIS_LTRIGGER||axis==AXIS_RTRIGGER)?left:0;}
        int getActionMasked(){return ACTION_MOVE;}
        boolean isFromSource(int source){return true;}
        int getHistorySize(){return 0;}
        float getHistoricalAxisValue(int axis,int item){throw new AssertionError();}
        long getHistoricalEventTime(int item){throw new AssertionError();}
    }
    static class SystemClock {
        static long now=1000;
        static long uptimeMillis(){return now+=100;}
    }
    static class Handler {
        Map<Runnable,Long> queued=new HashMap<>();
        void removeCallbacks(Runnable r){queued.remove(r);}
        boolean postDelayed(Runnable r,long ms){queued.put(r,ms);return true;}
        void fire(Runnable r){assert queued.remove(r)!=null;r.run();}
    }
    Handler main=new Handler();
    boolean active=true,closed,focused=true;
    boolean hasWindowFocus(){return focused;}
    KeyProbe host=this;
    String learning,held;
    int lastDevice;
    long lastRepeat;
    List<String> actions=new ArrayList<>(),results=new ArrayList<>();
    Consumer<String> input=actions::add;
    // No edit API. A write during capture must fail this test.
    static class Bindings {
        String getString(String key,String fallback){
            return switch(key){
                case "test-controller/"+KEYCODE_UNKNOWN+"/373", "test-controller/"+KEYCODE_BUTTON_R2 -> "quick";
                case "test-controller/"+KEYCODE_DPAD_DOWN -> "a";
                default -> fallback;
            };
        }
    }
    Bindings bindings=new Bindings();
    void assign(String key){throw new AssertionError("Unexpected assignment");}
""" + events.rstrip()[:-1] + """
    boolean down(int c){return key(new KeyEvent(c,ACTION_DOWN,0));}
    boolean up(int c){return key(new KeyEvent(c,ACTION_UP,0));}
    void begin(){
        results.clear();
        testKey(results::add);
        assert results.isEmpty() && main.queued.containsKey(testTimeout):results;
    }
    void expect(String status){
        assert results.equals(List.of(status)):results;
        assert actions.isEmpty():actions;
        assert !main.queued.containsKey(testTimeout);
        assert learning==null;
    }
    void check(){
        for(int reason=0;reason<4;reason++){
            active=reason!=0;closed=reason==1;focused=reason!=2;learning=reason==3?"quick":null;
            results.clear();
            testKey(results::add);
            assert results.equals(List.of("cancelled")) && main.queued.isEmpty();
            if(reason==3)assert learning.equals("quick");
        }
        learning=null;
        held="left";main.postDelayed(repeat,330);
        begin();
        assert held==null && main.queued.size()==1 && main.queued.get(testTimeout)==10000L;
        testKey(v->{throw new AssertionError("Probe replaced first callback");});
        dismissTestKey();
        testTimeout.run();
        assert results.isEmpty() && main.queued.isEmpty();
        // No passive observation. Normal mapped input must still route.
        assert down(KEYCODE_UNKNOWN);
        up(KEYCODE_UNKNOWN);
        assert actions.equals(List.of("quick"));
        actions.clear();
        begin();
        assert key(new KeyEvent(KEYCODE_BUTTON_A,ACTION_DOWN,1));
        assert up(KEYCODE_BUTTON_A);
        assert !down(KEYCODE_HOME) && !down(KEYCODE_POWER);
        assert results.isEmpty();
        main.fire(testTimeout);
        expect("timeout");
        begin();
        assert cancelTestKey();
        expect("cancelled");
        assert !cancelTestKey();
        for(int c:new int[]{KEYCODE_BACK, KEYCODE_BUTTON_B}){
            begin();assert down(c);up(c);expect("cancelled");
        }
        for(int c:new int[]{KEYCODE_BUTTON_A,KEYCODE_UNKNOWN,KEYCODE_DPAD_RIGHT,KEYCODE_BUTTON_R2}){
            begin();
            assert down(c);
            key(new KeyEvent(c,ACTION_DOWN,1));
            up(c);
            expect(c==KEYCODE_UNKNOWN||c==KEYCODE_BUTTON_R2?"mapped":"detected");
        }
        begin();
        assert motion(new MotionEvent(.25f));
        assert results.isEmpty();
        assert motion(new MotionEvent(.85f));
        down(KEYCODE_BUTTON_L2);
        up(KEYCODE_BUTTON_L2);
        motion(new MotionEvent(0));
        expect("detected");
        assert down(KEYCODE_BUTTON_A);
        assert actions.equals(List.of("a")):actions;
    }
    static class Stick extends MotionEvent {
        int id=7, action=ACTION_MOVE;
        float[] values=new float[15];
        Stick(){super(0);}
        Stick axis(int axis,float n){values[axis]=n;return this;}
        @Override int getDeviceId(){return id;}
        @Override int getActionMasked(){return action;}
        @Override float getAxisValue(int axis){return values[axis];}
    }
    void expectActions(String... expected){
        assert actions.equals(List.of(expected)):actions;
        actions.clear();
    }
    void navigation(){
        Stick s=new Stick();
        motion(s.axis(MotionEvent.AXIS_X,.59f));
        assert main.queued.isEmpty();
        motion(s.axis(MotionEvent.AXIS_X,.76f));
        motion(s.axis(MotionEvent.AXIS_Y,.81f));
        assert main.queued.get(repeat)==330L;
        main.fire(repeat);
        assert main.queued.get(repeat)==116L;
        expectActions("right","right");
        motion(s.axis(MotionEvent.AXIS_X,.41f).axis(MotionEvent.AXIS_Y,0));
        assert main.queued.containsKey(repeat);
        motion(s.axis(MotionEvent.AXIS_X,-.48f));
        assert main.queued.isEmpty();
        motion(s.axis(MotionEvent.AXIS_X,-.8f).axis(MotionEvent.AXIS_RZ,1));
        motion(s.axis(MotionEvent.AXIS_X,0));
        motion(s.axis(MotionEvent.AXIS_RZ,0).axis(MotionEvent.AXIS_Z,-.7f));
        expectActions("left","down","left");
        Stick other=new Stick();other.id=8;
        motion(other);
        assert main.queued.containsKey(repeat);
        s.action=MotionEvent.ACTION_CANCEL;
        motion(s);
        assert main.queued.isEmpty();
        s=new Stick();
        motion(s.axis(MotionEvent.AXIS_HAT_Y,1));
        assert main.queued.isEmpty();
        down(KEYCODE_DPAD_DOWN);
        key(new KeyEvent(KEYCODE_DPAD_DOWN,ACTION_DOWN,1));
        up(KEYCODE_DPAD_DOWN);
        motion(s);
        expectActions("a");
        motion(s.axis(MotionEvent.AXIS_HAT_Y,0));
        down(KEYCODE_DPAD_RIGHT);
        motion(s.axis(MotionEvent.AXIS_HAT_X,1));
        key(new KeyEvent(KEYCODE_DPAD_RIGHT,ACTION_DOWN,1));
        assert main.queued.isEmpty();
        up(KEYCODE_DPAD_RIGHT);
        key(new KeyEvent(KEYCODE_DPAD_RIGHT,ACTION_DOWN,2));
        motion(s);
        motion(s);
        assert main.queued.isEmpty();
        motion(s.axis(MotionEvent.AXIS_HAT_X,0));
        expectActions("right","right");
        motion(s.axis(MotionEvent.AXIS_HAT_Y,-1));
        down(KEYCODE_DPAD_UP);
        assert main.queued.isEmpty();
        motion(s.axis(MotionEvent.AXIS_HAT_Y,0));
        up(KEYCODE_DPAD_UP);
        expectActions("up");
        motion(s.axis(MotionEvent.AXIS_X,1));
        focused=false;
        main.fire(repeat);
        motion(s);
        assert main.queued.isEmpty();
        focused=true;
        s.id=99;
        motion(s);
        main.fire(repeat);
        assert main.queued.isEmpty();
        expectActions("right","right");
        begin();
        motion(s);
        assert cancelTestKey()&&main.queued.isEmpty();
        expectActions();
    }
    public static void main(String[] args){
        new KeyProbe().check();
        new KeyProbe().navigation();
        System.out.println("D-pad and hat overlap, remaps, both sticks, deadzones, repeat and cancel passed");
    }

}
"""
with tempfile.TemporaryDirectory() as tmp:
    path = Path(tmp) / 'KeyProbe.java'
    path.write_text(java)
    subprocess.run(['java', '-ea', str(path)], check=True)
print('Button probe passed with Java doubles including system keys, cancellation, timeout, mapping, repeats and shared triggers')

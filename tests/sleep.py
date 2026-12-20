"""Exercise production ConsoleSleep against a controllable platform clock and media service."""
from pathlib import Path
import json
import subprocess
import tempfile

java = Path(__file__).resolve().parents[1] / 'app/src/main/java/dev/thor/home'
body = (java/'ConsoleSleep.java').read_text()
body = body[body.index('final class ConsoleSleep'):]
stubs = """
import java.util.HashMap;
class SharedPreferences extends HashMap<String,Boolean> {
    boolean getBoolean(String k,boolean d){return getOrDefault(k,d);}
    Editor edit(){return new Editor();}
    class Editor { Editor putBoolean(String k,boolean v){put(k,v);return this;} void apply(){} }
}
class Context {
    static final int MODE_PRIVATE=0,RECEIVER_NOT_EXPORTED=4;
    SharedPreferences prefs=new SharedPreferences();
    SharedPreferences getSharedPreferences(String key,int mode){return prefs;}
}
class Build {static class VERSION{static int SDK_INT=35;}}
record Intent(String getAction) {static final String ACTION_SCREEN_ON="on",ACTION_SCREEN_OFF="off";}
abstract class BroadcastReceiver{abstract void onReceive(Context c,Intent event);}
class IntentFilter{IntentFilter(String action){}void addAction(String a){}}
class KeyguardManager{boolean locked;boolean isKeyguardLocked(){return locked;}}
class PowerManager {boolean active=true;boolean isInteractive(){return active;}}
class BatteryManager {int percent=80;static int BATTERY_PROPERTY_CAPACITY=4;int getIntProperty(int key){return percent;}}
record KeyEvent(int action,int code){static final int ACTION_UP=1,ACTION_DOWN=0,KEYCODE_MEDIA_PAUSE=127;}
class AudioManager{
    static final int MODE_NORMAL=0;
    int mode,events;boolean playing=true;
    int getMode(){return mode;}
    boolean isMusicActive(){return playing;}
    void dispatchMediaKeyEvent(KeyEvent k){assert k.code()==127&&k.action()==events%2;events++;}
}
class AccessibilityService extends Context{
    static final int GLOBAL_ACTION_LOCK_SCREEN=8;
    int locks,changed,cleanup;boolean denied,blocked;
    AudioManager audio=new AudioManager();
    PowerManager power=new PowerManager();
    KeyguardManager lock=new KeyguardManager();
    BatteryManager battery=new BatteryManager();
    BroadcastReceiver receiver;
    <T>T getSystemService(Class<T> c){
        return c.cast(c==AudioManager.class?audio:c==PowerManager.class?power:c==KeyguardManager.class?lock:battery);
    }
    void registerReceiver(BroadcastReceiver r,IntentFilter f,int flags){assert flags==4;registerReceiver(r,f);}
    void registerReceiver(BroadcastReceiver r,IntentFilter f){
        if(blocked)throw new SecurityException();assert receiver==null;receiver=r;
    }
    void unregisterReceiver(BroadcastReceiver r){assert receiver==r;receiver=null;}
    boolean performGlobalAction(int code){assert code==8;if(denied)return false;locks++;return true;}
    void screen(boolean active){power.active=active;receiver.onReceive(this,new Intent(active?"on":"off"));}
}
class SystemClock{static long now=123456,up=123456;static long uptimeMillis(){return up;}static long elapsedRealtime(){return now;}}
class Looper {static Looper getMainLooper(){return new Looper();}}
class Handler {
    static Runnable queued;static long delay;
    Handler(Looper l){}
    boolean postDelayed(Runnable r,long ms){assert queued==null;queued=r;delay=ms;return true;}
    void removeCallbacks(Runnable r){if(queued==r)queued=null;}
    static void fire(long late){SystemClock.now+=delay+late;queued.run();}
}
"""
test = """
class Test {
    static AccessibilityService s=new AccessibilityService();
    static ConsoleSleep c=new ConsoleSleep(s,()->s.changed++,()->s.cleanup++);
    static void check(String state){assert ConsoleSleep.status(s,c).contains(state):ConsoleSleep.status(s,c);}
    static void report(){System.out.println(ConsoleSleep.status(s,c));}
    public static void main(String[] args){
        c.connect();c.action("now");c.action("5");
        assert s.locks==0&&s.receiver==null&&Handler.queued==null;
        ConsoleSleep.enable(s,true);
        s.blocked=true;c.connect();c.action("5");check("failed");assert Handler.queued==null;
        s.blocked=false;c.connect();c.connect();
        c.action("1");assert Handler.queued==null;
        c.action("5");assert Handler.delay==300000;report();
        Runnable old=Handler.queued;c.action("15");old.run();assert Handler.delay==900000;
        old=Handler.queued;c.action("cancel");old.run();assert s.locks==0;check("cancelled");
        c.action("30");Handler.fire(15001);check("expired");assert s.locks==0;
        c.action("60");Handler.fire(0);check("locked");assert s.locks==1;
        c.action("120");s.audio.mode=3;Handler.fire(0);check("call");
        c.action("now");check("call");s.audio.mode=0;
        s.lock.locked=true;c.action("now");check("asleep");s.lock.locked=false;
        s.denied=true;c.action("now");check("failed");s.denied=false;assert s.locks==1;
        c.action("now");assert s.locks==2;
        c.action("90");old=Handler.queued;s.screen(false);old.run();check("cancelled");
        assert s.locks==2&&s.audio.events==0&&s.cleanup==1;
        c.action("now");check("asleep");s.screen(true);
        c.action("pauseOn");s.screen(false);s.screen(false);
        assert s.audio.events==2&&s.cleanup==2;
        SystemClock.now+=90000;s.battery.percent=78;s.screen(true);report();
        s.audio.playing=false;s.screen(false);s.battery.percent=81;s.screen(true);report();
        s.audio.playing=true;s.audio.mode=2;s.screen(false);
        s.battery.percent=-1;s.screen(true);report();
        assert s.audio.events==2;
        // A completed cycle from before opt-in must not appear in the report.
        s.audio.mode=0;c.action("5");old=Handler.queued;
        c.action("startReport");report();
        assert Handler.queued==old;c.action("cancel");
        c.action("pauseOff");
        s.battery.percent=88;s.screen(false);s.screen(false);
        SystemClock.now+=3600000;SystemClock.up+=900000;s.battery.percent=85;
        s.screen(true);s.screen(true);report();
        // More than six events must evict the oldest ones. No fabricated
        // battery reading, invalid uptime or negative estimated suspend.
        for(int i=1;i<=7;i++){
            s.screen(false);SystemClock.now+=i*1000;
            SystemClock.up+=i*1000+(i==7?4:i==6?1:0);
            s.battery.percent=i==7?-1:85+i;s.screen(true);
        }
        c.action("startReport");report();
        c.action("5");old=Handler.queued;
        c.action("stopReport");report();
        assert old==Handler.queued;c.action("cancel");
        c.action("startReport");s.screen(false);
        SystemClock.now+=2300;s.screen(true);report();

        s.audio.mode=0;c.action("5");c.interrupt();check("interrupted");assert Handler.queued==null;
        c.action("5");old=Handler.queued;BroadcastReceiver stale=s.receiver;
        c.close();old.run();stale.onReceive(s,new Intent("off"));
        assert s.receiver==null&&s.locks==2&&s.audio.events==2&&s.changed>0;
        ConsoleSleep.enable(s,false);report();
        Build.VERSION.SDK_INT=29;
        ConsoleSleep.enable(s,true);c.connect();s.screen(false);assert s.audio.events==2;c.close();
    }
}
"""
with tempfile.TemporaryDirectory() as directory:
    path = Path(directory)/'Test.java'
    path.write_text(stubs+body+test)
    subprocess.run(['javac','--release','17',str(path)], check=True)
    output = subprocess.check_output(['java','-ea','-cp',directory,'Test'],text=True)
    timer,standby,charged,unknown,start,first,full,cleared,again,off = map(json.loads,output.splitlines())
    assert not standby['reporting'] and not standby['cycles']
    assert start['reporting'] and not start['cycles'] and start['seconds']==300
    assert first['cycles']==[dict(ms=3600000,suspended=2700000,before=88,after=85)]
    assert [c['ms'] for c in full['cycles']]==[7000,6000,5000,4000,3000,2000]
    assert full['cycles'][0]==dict(ms=7000,suspended=None,before=91,after=None)
    assert full['cycles'][1]['suspended']==0
    assert cleared['seconds']==300 and not cleared['reporting'] and not cleared['cycles']
    assert cleared['standbySeconds'] is None and cleared['batteryDrop'] is None
    assert len(again['cycles'])==1 and again['cycles'][0]['suspended']==2300
    assert not off['cycles'] and not off['reporting']
    assert timer['seconds']==300 and timer['result']=='scheduled'
    assert standby['standbySeconds']==90 and standby['batteryDrop']==2 and standby['pauseMedia']
    assert charged['batteryDrop']==-3 and unknown['batteryDrop'] is None
    assert not off['enabled'] and not off['pauseMedia'] and off['standbySeconds'] is None
print('PASS Console sleep consent, calls, timer expiry and replacement, pause-only media, six-cycle suspend estimates, clear and cleanup')

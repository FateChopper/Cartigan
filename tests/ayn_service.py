"""Run the real AYN service, foreground routing and key probe with Android host doubles."""
from pathlib import Path
import subprocess
import tempfile
import xml.etree.ElementTree as ET

root = Path(__file__).resolve().parents[1] / 'app/src/main'
java = root / 'java/dev/thor/home'
android = '{http://schemas.android.com/apk/res/android}'
service, = [node for node in ET.parse(root / 'AndroidManifest.xml').iter('service')
            if node.get(android + 'name', '').endswith('.AynKeyService')]
assert service.get(android + 'permission') == 'android.permission.BIND_ACCESSIBILITY_SERVICE'
assert service.find('meta-data').get(android + 'resource') == '@xml/ayn_key_service'
settings = ET.parse(root / 'res/xml/ayn_key_service.xml').getroot()
assert settings.get(android + 'canRequestFilterKeyEvents') == 'true'
assert settings.get(android + 'accessibilityFlags') == 'flagRequestFilterKeyEvents'
assert settings.get(android + 'canRetrieveWindowContent') == 'false'


def method(file, signature):
    source = (java / file).read_text()
    start = source.index('    ' + signature + ' {')
    return source[start:source.index('\n    }', start) + 6]


stubs = """
package dev.thor.home;

record KeyEvent(int getScanCode, InputDevice getDevice, int getAction, int getRepeatCount, boolean isCanceled) {
    int getKeyCode(){return getScanCode==945 ? 24 : 0;}
    long getDownTime(){return SystemClock.down;}
}
class SystemClock {
    static long now=1000,down=1000;
    static long uptimeMillis(){return now;}
}
class Display {
    static int DEFAULT_DISPLAY=0,STATE_ON=2;
    int id=0,state=2;
    boolean valid=true;
    int getDisplayId(){return id;}
    boolean isValid(){return valid;}
    int getState(){return state;}
}
class KeyguardManager {
    boolean locked;
    boolean isKeyguardLocked(){return locked;}
}
record InputDevice(String getName, boolean isExternal) {}
class Intent {}
class AccessibilityEvent {}
class AccessibilityService {
    int disables;
    public void disableSelf() { disables++; }
    protected void onServiceConnected() {}
    public boolean onUnbind(Intent i) { return false; }
    public void onDestroy() {}
    protected boolean onKeyEvent(KeyEvent event) { return false; }
    public void onAccessibilityEvent(AccessibilityEvent event) {}
    public void onInterrupt() {}
}
class ConsoleSleep {
    static boolean enabled;
    ConsoleSleep(Object host, Runnable changed, Runnable screenOff){}
    static void enable(Object host,boolean on){enabled=on;}
    static boolean enabled(Object host){return enabled;}
    static String status(Object host,ConsoleSleep service){return "";}
    void connect(){}void close(){}void interrupt(){}void action(String key){}
}
class ShelfRocker {
    static boolean shelf;
    static boolean accept;
    static int delivered;
    static boolean filteredVolume(KeyEvent e){
        if(!shelf)return false;
        assert OutsideVolume.unlocked && OutsideVolume.outside;
        delivered++;
        return accept;
    }
    static boolean volumeKey(int code){return code==24||code==25||code==164;}
    static int checks;
    static boolean focused(){checks++;return shelf;}
}
class OutsideVolume {
    static void migrateAynChoice(Object host, boolean bound){}
    static boolean enabled=true, outside, unlocked=true;
    static boolean unlocked(Object host){return unlocked;}
    static boolean ayn(Object host){return enabled;}
    static boolean optedIn(Object host){return outside;}
    static void choose(Object host,boolean a,boolean b){enabled=a;outside=b;}
    void close(){}
    static int adjusted;
    boolean key(Object host,KeyEvent e,boolean home){
        if(e.getScanCode()!=945 || !outside || home)return false;
        adjusted++;
        return true;
    }
}
class MainActivity {
    boolean acceptVolume;
    int localKeys;
    boolean filteredVolume(KeyEvent event){
        assert hasWindowFocus() && OutsideVolume.outside && OutsideVolume.unlocked;
        assert ShelfRocker.volumeKey(event.getKeyCode());
        localKeys++;
        return acceptVolume;
    }
    void reportSleep(){}
    void reportVolumeScope(){}
    MainActivity hardware=this, media=this, web=this, pad;
    boolean running=true, ready=true, focused=true, rendererLost, dispatching, homeChooserOpen, playing;
    boolean connected;
    int opens;
    String learning, testResult;
    boolean hasWindowFocus() { return focused; }
    long nativeAynSince=-1;
    MainActivity shell=this, parent=this, desk, rescue, entrance=this;
    Object pendingProfile;
    Display display=new Display();
    KeyguardManager lock=new KeyguardManager();
    boolean nativeStartup, ending, gone, retryRequested, startedWeb, busy, pressed;
    boolean hint, attached=true;
    int nativeOpens;
    MainActivity getParent(){return parent;}
    boolean isAttachedToWindow(){return attached;}
    boolean isFinishing(){return ending;}
    boolean isDestroyed(){return gone;}
    boolean canOpen(){return !busy;}
    boolean canUseAyn(){return !pressed;}
    Display getDisplay(){return display;}
    KeyguardManager getSystemService(Class<?> type){return lock;}
    void aynHint(boolean active){hint=active;}
    void openDesk(){assert desk==null;nativeOpens++;desk=this;}
    void toggleAynPanel(){opens++;}
    boolean active() { return playing; }
    void finishTest(String value) { testResult=value; }
    void emit(String name, String value) {
        if (name.equals("aynState")) connected=value.equals("on");
        else {
            throw new AssertionError("AYN must never send library input");
        }
    }
""" + method('MainActivity.java', 'void reportAyn()') + method('MainActivity.java', 'private boolean ownsNativeAyn()') + method('MainActivity.java', 'void aynPressed(long downTime)') + """
""" + method('Hardware.java', 'boolean filteredAyn()') + """
}
class VerifyService {
    static final InputDevice GPIO = new InputDevice("gpio-keys", false);
    static final KeyEvent DOWN = new KeyEvent(194, GPIO, 0, 0, false);
    static final KeyEvent UP = new KeyEvent(194, GPIO, 1, 0, false);
    static void tap(AynKeyService service) {
        assert service.onKeyEvent(DOWN);
        assert service.onKeyEvent(DOWN);
        assert service.onKeyEvent(new KeyEvent(194, GPIO, 0, 1, false));
        assert service.onKeyEvent(UP);
    }
    public static void main(String[] args) {
        var service = new AynKeyService();
        var home = new MainActivity();
        AynKeyService.attach(home);
        assert !home.connected && !service.onKeyEvent(DOWN);
        service.onServiceConnected();
        assert home.connected;
        assert !service.onKeyEvent(new KeyEvent(102, GPIO, 0, 0, false));
        assert !service.onKeyEvent(new KeyEvent(194, null, 0, 0, false));
        assert !service.onKeyEvent(new KeyEvent(194, new InputDevice("gpio-keys", true), 0, 0, false));
        assert !service.onKeyEvent(new KeyEvent(194, new InputDevice("usb", false), 0, 0, false));
        assert home.opens == 0;
        tap(service);
        assert home.opens == 1;
        home.focused=false; tap(service); home.focused=true;
        home.playing=true; tap(service); home.playing=false;
        home.dispatching=true; tap(service); home.dispatching=false;
        home.running=false; tap(service); home.running=true;
        home.learning="quick"; tap(service); home.learning=null;
        home.testResult="pending"; tap(service);
        assert home.testResult.equals("filtered");
        AynKeyService.detach(home);
        tap(service);
        assert home.opens == 1 : "opened during probe, mapping, launch or while away";

        var nativeHome=new MainActivity();
        nativeHome.ready=false;
        nativeHome.web=null;
        nativeHome.pad=nativeHome;
        AynKeyService.attach(nativeHome);
        tap(service);
        assert nativeHome.nativeOpens==0 && nativeHome.opens==0 : "loading";
        nativeHome.nativeStartup=true;
        nativeHome.reportAyn();
        assert nativeHome.hint;
        tap(service);tap(service);
        assert nativeHome.nativeOpens==1 && nativeHome.opens==0 : "no duplicate or Quick";
        nativeHome.desk=null;
        nativeHome.display.id=1;tap(service);
        nativeHome.reportAyn();assert !nativeHome.hint;
        nativeHome.display.id=0;nativeHome.reportAyn();
        nativeHome.display.valid=false;tap(service);nativeHome.display.valid=true;
        nativeHome.display.state=1;tap(service);nativeHome.display.state=2;
        nativeHome.lock.locked=true;tap(service);nativeHome.lock.locked=false;
        nativeHome.lock=null;tap(service);nativeHome.lock=new KeyguardManager();
        nativeHome.attached=false;tap(service);nativeHome.attached=true;
        nativeHome.parent=home;tap(service);nativeHome.parent=nativeHome;
        nativeHome.focused=false;tap(service);nativeHome.focused=true;
        nativeHome.gone=true;tap(service);nativeHome.gone=false;
        nativeHome.ending=true;tap(service);nativeHome.ending=false;
        nativeHome.running=false;tap(service);nativeHome.running=true;
        nativeHome.playing=true;tap(service);nativeHome.playing=false;
        nativeHome.dispatching=true;tap(service);nativeHome.dispatching=false;
        nativeHome.homeChooserOpen=true;tap(service);nativeHome.homeChooserOpen=false;
        nativeHome.pressed=true;tap(service);nativeHome.pressed=false;
        nativeHome.rescue=home;tap(service);nativeHome.rescue=null;
        nativeHome.busy=true;tap(service);nativeHome.busy=false;
        nativeHome.retryRequested=true;tap(service);nativeHome.retryRequested=false;
        nativeHome.startedWeb=true;tap(service);nativeHome.startedWeb=false;
        nativeHome.rendererLost=true;tap(service);nativeHome.rendererLost=false;
        nativeHome.pendingProfile=home;tap(service);nativeHome.pendingProfile=null;
        SystemClock.now+=510;tap(service);
        nativeHome.reportAyn();
        SystemClock.down=SystemClock.now-1;tap(service);
        SystemClock.down=SystemClock.now+1;tap(service);
        SystemClock.down=SystemClock.now;
        assert nativeHome.nativeOpens==1 && nativeHome.opens==0 : "unsafe native handoff";
        tap(service);
        assert nativeHome.nativeOpens==2 && nativeHome.opens==0;
        nativeHome.desk=null;
        AynKeyService.detach(nativeHome);
        nativeHome.aynPressed(SystemClock.down);
        tap(service);
        assert nativeHome.nativeOpens==2 : "detached owner";
        System.out.println("PASS native AYN top-only choice, overlays, lock, age, focus, service ownership and lifecycle");

        var next = new MainActivity();
        AynKeyService.attach(next);
        AynKeyService.detach(home);
        assert service.onKeyEvent(DOWN) && next.opens == 1;
        var fresh = new AynKeyService();
        fresh.onServiceConnected();
        service.onDestroy();
        assert !service.onKeyEvent(DOWN);
        tap(fresh);
        assert next.opens == 2;
        assert !AynKeyService.configure(next,"on");
        assert AynKeyService.scope(next).equals("on") && AynKeyService.active();
        KeyEvent rocker=new KeyEvent(945,GPIO,0,0,false);
        assert !fresh.onKeyEvent(rocker) && next.localKeys==1;
        // A key filter can see the whole gesture even if the firmware never
        // delivers it to Activity.dispatchKeyEvent. Reuse only the local meter.
        next.acceptVolume=true;
        assert fresh.onKeyEvent(rocker);
        assert fresh.onKeyEvent(new KeyEvent(945,GPIO,0,1,false));
        assert fresh.onKeyEvent(new KeyEvent(945,GPIO,1,0,false));
        assert next.localKeys==4 && OutsideVolume.adjusted==0;
        OutsideVolume.unlocked=false;
        assert !fresh.onKeyEvent(rocker) && next.localKeys==4;
        OutsideVolume.unlocked=true;next.acceptVolume=false;
        AynKeyService.detach(next);
        ShelfRocker.shelf=true;
        assert !fresh.onKeyEvent(rocker) && OutsideVolume.adjusted==0;
        ShelfRocker.accept=true;
        assert fresh.onKeyEvent(rocker) : "focused shelf missed filtered key";
        assert fresh.onKeyEvent(new KeyEvent(945,GPIO,0,1,false));
        assert fresh.onKeyEvent(new KeyEvent(945,GPIO,1,0,false));
        assert ShelfRocker.delivered==4 && OutsideVolume.adjusted==0;
        OutsideVolume.unlocked=false;
        assert !fresh.onKeyEvent(rocker) && ShelfRocker.delivered==4;
        OutsideVolume.unlocked=true;
        ShelfRocker.accept=false;
        ShelfRocker.shelf=false;
        assert fresh.onKeyEvent(rocker) && OutsideVolume.adjusted==1;
        AynKeyService.attach(next);
        next.focused=false;
        // A resumed but unfocused Home yields the rocker to the enabled service.
        assert fresh.onKeyEvent(rocker) && OutsideVolume.adjusted==2;
        ShelfRocker.shelf=true;
        assert !fresh.onKeyEvent(rocker) && OutsideVolume.adjusted==2;
        ShelfRocker.shelf=false;
        int checks=ShelfRocker.checks;
        assert !fresh.onKeyEvent(new KeyEvent(102,GPIO,0,0,false));
        assert ShelfRocker.checks==checks : "gamepad input must skip window checks";
        next.focused=true;
        assert !fresh.onKeyEvent(rocker) && OutsideVolume.adjusted==2;
        AynKeyService.restore();
        assert !fresh.onKeyEvent(DOWN) && fresh.disables==0 && !AynKeyService.active();
        assert !AynKeyService.configure(next,"ayn") && AynKeyService.active();
        assert !AynKeyService.configure(next,"off") && fresh.disables==0;
        next.acceptVolume=true;
        assert !fresh.onKeyEvent(rocker) && next.localKeys==5;
        next.focused=false;
        assert !fresh.onKeyEvent(rocker) && OutsideVolume.adjusted==2;
        next.focused=true;
        AynKeyService.restore();
        assert fresh.disables == 1;
        fresh.onUnbind(null);
        assert !next.connected && !fresh.onKeyEvent(DOWN);
        fresh.onDestroy();
        assert !OutsideVolume.enabled;
        assert AynKeyService.sleepAction(next,"settings") && !OutsideVolume.enabled;
        assert AynKeyService.sleepAction(next,"on");
        var third = new AynKeyService();
        third.onServiceConnected();
        assert !third.onKeyEvent(DOWN) && !AynKeyService.active();
        AynKeyService.configure(next,"on");
        AynKeyService.configure(next,"off");
        assert third.disables==0 && ConsoleSleep.enabled;
        AynKeyService.configure(next,"ayn");
        AynKeyService.restore();
        assert third.disables==0 && !OutsideVolume.enabled && !OutsideVolume.outside;
        AynKeyService.sleepAction(next,"off");
        assert third.disables==1;
        third.onDestroy();
        assert AynKeyService.configure(next,"ayn");
        assert AynKeyService.sleepAction(next,"settings") && OutsideVolume.enabled;
    }
}
"""

with tempfile.TemporaryDirectory() as tmp:
    source = (java / 'AynKeyService.java').read_text()
    host = Path(tmp) / 'AynKeyService.java'
    host.write_text('\n'.join(line for line in source.splitlines() if not line.startswith('import android.')))
    test = Path(tmp) / 'VerifyService.java'
    test.write_text(stubs)
    subprocess.run(['javac', '--release', '17', '-d', tmp, host, java / 'AynSignal.java', test], check=True)
    subprocess.run(['java', '-ea', '-cp', tmp, 'dev.thor.home.VerifyService'], check=True)
print('PASS AYN service gating, event consumption, key probe, foreground routing and restore')

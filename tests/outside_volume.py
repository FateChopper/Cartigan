"""Exercise real external rocker ownership, consent and window failures with Android host doubles."""
from pathlib import Path
import subprocess
import tempfile

main = Path(__file__).resolve().parents[1]/'app/src/main'
java = main/'java/dev/thor/home'
source = (java/'OutsideVolume.java').read_text()
service = (java/'AynKeyService.java').read_text()
assert 'SYSTEM_ALERT_WINDOW' not in (main/'AndroidManifest.xml').read_text()
assert 'canRetrieveWindowContent="false"' in (main/'res/xml/ayn_key_service.xml').read_text()
assert 'volume.key(this, event, localVolume())' in service and 'volume.close()' in service
for token in ('Log.', 'WebView', 'getRootInActiveWindow', 'getWindows(', 'getUnicodeChar', 'MATCH_PARENT'):
    assert token not in source + service, token

stubs = """
import java.util.*;
class Context {
    static final int MODE_PRIVATE=0;
    final SharedPreferences options=new SharedPreferences();
    final AudioManager audio=new AudioManager();
    final KeyguardManager lock=new KeyguardManager();
    final PowerManager screen=new PowerManager();
    final WindowManager windows=new WindowManager();
    SharedPreferences getSharedPreferences(String name,int mode){
        assert name.equals("cartigan_rocker");return options;
    }
    <T> T getSystemService(Class<T> type){
        return type.cast(type==AudioManager.class ? audio : type==KeyguardManager.class ? lock :
            type==PowerManager.class ? screen : windows);
    }
}
class SharedPreferences extends HashMap<String,Object>{
    boolean getBoolean(String name,boolean fallback){return (boolean)getOrDefault(name,fallback);}
    String getString(String name,String fallback){return (String)getOrDefault(name,fallback);}
    SharedPreferences edit(){return this;}
    SharedPreferences putBoolean(String name,boolean value){put(name,value);return this;}
    SharedPreferences putString(String name,String value){put(name,value);return this;}
    void apply(){}
}
class Looper {static Looper getMainLooper(){return new Looper();}}
class Handler {
    static Runnable timeout;
    Handler(Looper l){}
    void removeCallbacks(Runnable task){if(task==timeout)timeout=null;}
    void postDelayed(Runnable task,long ms){assert timeout==null && ms>=1000 && ms<=2000; timeout=task;}
}
class VolumeMeter {
    static int adjusted, released;
    static boolean denied;
    static java.util.function.BooleanSupplier guard;
    VolumeMeter(FrameLayout panel,java.util.function.BooleanSupplier outside){guard=outside;}
    void style(boolean show,String accent,boolean dark,boolean motion,boolean haptics){
        assert show && dark && accent.equals("#007e71") && motion && haptics;
    }
    void pause(){}
    boolean key(KeyEvent event){
        if(denied)return false;
        if(event.getAction()==1||event.isCanceled())released++;else adjusted++;
        return true;
    }
}
class AynKeyService {static boolean home;static boolean localVolume(){return home;}}
class FrameLayout {
    Object parent;
    FrameLayout(Context context){}
    Object getParent(){return parent;}
}
class WindowManager {
    boolean blocked,detached;
    int visible;
    static class LayoutParams {
        int gravity;
        LayoutParams(int w,int h,int type,int flags,int format){
            assert w==-2 && h==-2 && type==2032 && flags==7;
        }
    }
    void addView(FrameLayout panel,LayoutParams params){
        assert params.gravity==3;
        if(blocked)throw new SecurityException();
        if(!detached){panel.parent=this;visible++;assert visible==1;}
    }
    void removeViewImmediate(FrameLayout panel){assert panel.parent==this;visible--;panel.parent=null;}
}
class PixelFormat {static final int TRANSLUCENT=-3;}
class Gravity {static final int TOP=1,CENTER_HORIZONTAL=2;}
class KeyguardManager {boolean locked;boolean isKeyguardLocked(){return locked;}}
class PowerManager {boolean on=true;boolean isInteractive(){return on;}}
class AudioManager {
    static final int MODE_NORMAL=0;
    int mode;boolean fixed;
    int getMode(){return mode;}boolean isVolumeFixed(){return fixed;}
}
record KeyEvent(int getKeyCode,int getAction,int getRepeatCount,long getDownTime,boolean isCanceled){
    static final int KEYCODE_VOLUME_UP=24, KEYCODE_VOLUME_DOWN=25, KEYCODE_VOLUME_MUTE=164,
        ACTION_DOWN=0,ACTION_UP=1;
}
"""
body = source[source.index('final class OutsideVolume'):]
body = body[:body.index('    static void migrateAynChoice')] + body[body.index('    static boolean optedIn'):]
body = body.replace('final class OutsideVolume {','''final class OutsideVolume {
    static final int WRAP_CONTENT=-2,TYPE_ACCESSIBILITY_OVERLAY=2032,
        FLAG_NOT_FOCUSABLE=1,FLAG_NOT_TOUCHABLE=2,FLAG_SECURE=4;''')
checks = """
class Test {
    public static void main(String[] args){
        Context c=new Context();
        OutsideVolume v=new OutsideVolume();
        assert !OutsideVolume.ayn(c);
        KeyEvent down=new KeyEvent(24,0,0,1,false), up=new KeyEvent(24,1,0,1,false);
        KeyEvent repeat=new KeyEvent(24,0,1,1,false);
        assert !v.key(c,down,false);
        OutsideVolume.choose(c,false,true);
        assert !OutsideVolume.ayn(c) && OutsideVolume.optedIn(c);
        OutsideVolume.style(c,false,"#123456",true);
        assert !v.key(c,down,false);
        OutsideVolume.style(c,true,"not a color",true);
        OutsideVolume.restoreMeter(c,new VolumeMeter(null,()->true));
        assert !v.key(c,new KeyEvent(42,0,0,1,false),false);
        assert !v.key(c,down,true);
        c.lock.locked=true;assert !v.key(c,down,false);c.lock.locked=false;
        c.screen.on=false;assert !v.key(c,down,false);c.screen.on=true;
        c.audio.mode=2;assert !v.key(c,down,false);c.audio.mode=0;
        c.audio.fixed=true;assert !v.key(c,down,false);c.audio.fixed=false;
        c.windows.blocked=true;assert !v.key(c,down,false);c.windows.blocked=false;
        c.windows.detached=true;assert !v.key(c,down,false);c.windows.detached=false;
        VolumeMeter.denied=true;assert !v.key(c,down,false);VolumeMeter.denied=false;
        assert c.windows.visible==0 && VolumeMeter.adjusted==0 && Handler.timeout==null;
        assert !v.key(c,repeat,false) && !v.key(c,up,false);
        assert v.key(c,down,false) && v.key(c,repeat,false) && c.windows.visible==1;
        assert VolumeMeter.adjusted==2;
        Handler.timeout.run();
        assert c.windows.visible==0 && Handler.timeout==null;
        assert v.key(c,up,true) && !v.key(c,up,true);
        assert v.key(c,down,false);
        c.lock.locked=true;assert v.key(c,repeat,false) && c.windows.visible==0;
        assert VolumeMeter.adjusted==3 && v.key(c,up,false);
        c.lock.locked=false;
        // On local focus return, hide the external overlay immediately. Do
        // not replay held keys or let a delayed release break a newer hold.
        KeyEvent second=new KeyEvent(24,0,0,2,false);
        assert v.key(c,second,false) && c.windows.visible==1;
        assert !v.key(c,up,false);
        assert v.key(c,new KeyEvent(24,0,1,2,false),true);
        assert c.windows.visible==0 && Handler.timeout==null && VolumeMeter.adjusted==4;
        assert v.key(c,new KeyEvent(24,1,0,2,false),true);
        assert !v.key(c,down,true) && !v.key(c,up,true);
        assert v.key(c,down,false) && c.windows.visible==1;
        assert v.key(c,up,true) && c.windows.visible==0;
        assert Handler.timeout==null && VolumeMeter.adjusted==5;
        assert v.key(c,down,false);
        assert VolumeMeter.guard.getAsBoolean() && Handler.timeout!=null;
        c.lock.locked=true;assert !VolumeMeter.guard.getAsBoolean();c.lock.locked=false;
        AynKeyService.home=true;assert !VolumeMeter.guard.getAsBoolean();AynKeyService.home=false;
        c.screen.on=false;assert !VolumeMeter.guard.getAsBoolean();c.screen.on=true;
        OutsideVolume.choose(c,false,false);assert !VolumeMeter.guard.getAsBoolean();
        OutsideVolume.choose(c,false,true);
        assert v.key(c,up,false) && VolumeMeter.released==1;
        assert v.key(c,down,false) && v.key(c,new KeyEvent(24,0,1,1,true),false);
        assert VolumeMeter.released==2;
        v.close();v.close();
        // A late DOWN must not steal the current press, even when it has
        // repeatCount zero. The current UP must reach the meter to stop it.
        for(int code:new int[]{24,25,164}){
            int before=VolumeMeter.adjusted, releases=VolumeMeter.released;
            assert v.key(c,new KeyEvent(code,0,0,200,false),false);
            assert v.key(c,new KeyEvent(code,0,0,100,false),false);
            assert v.key(c,new KeyEvent(code,0,1,100,false),false);
            assert v.key(c,new KeyEvent(code,1,0,200,false),false) : "lost the newer UP";
            assert VolumeMeter.adjusted==before+1 && VolumeMeter.released==releases+1;
        }
        // An old press remains consumed after timeout, even if a new overlay
        // has been opened for the opposite direction.
        KeyEvent old=new KeyEvent(24,0,0,300,false);
        assert v.key(c,old,false);
        Handler.timeout.run();
        int before=VolumeMeter.adjusted, releases=VolumeMeter.released;
        assert v.key(c,old,false);
        assert c.windows.visible==0 && Handler.timeout==null : "retired DOWN reopened overlay";
        assert v.key(c,new KeyEvent(25,0,0,400,false),false);
        assert v.key(c,new KeyEvent(24,0,3,300,false),false);
        assert v.key(c,new KeyEvent(24,1,0,300,false),false);
        assert c.windows.visible==1 && VolumeMeter.adjusted==before+1;
        assert VolumeMeter.released==releases;
        assert v.key(c,new KeyEvent(25,1,0,400,false),false);
        assert VolumeMeter.released==releases+1;
        v.close();
    }
}
"""
with tempfile.TemporaryDirectory() as tmp:
    path = Path(tmp)/'OutsideVolume.java'
    path.write_text(stubs+body+checks)
    subprocess.run(['javac','--release','17',path],check=True)
    subprocess.run(['java','-ea','-cp',tmp,'Test'],check=True)
print('PASS rocker consent, foreground handoff, lock/call guards, failed windows, stale presses and held-key release')

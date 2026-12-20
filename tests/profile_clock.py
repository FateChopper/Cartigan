"""Exercise the real launch lifecycle and PlayClock with a deterministic Android clock."""
from pathlib import Path
from subprocess import run
from tempfile import TemporaryDirectory

src = Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
host = (src/'MainActivity.java').read_text()
clock = (src/'PlayClock.java').read_text()
clock = clock[clock.index('final class PlayClock'):]

def section(start, end):
    i = host.index(start)
    return host[i:host.index(end, i)]

probe = """
import java.util.*;
class Activity extends Context {
    BroadcastReceiver listener;
    boolean denyLockQuery;
    boolean locked;
    void registerReceiver(BroadcastReceiver r,IntentFilter f,int flags){assert listener==null;listener=r;}
    void registerReceiver(BroadcastReceiver r,IntentFilter f){registerReceiver(r,f,0);}
    void unregisterReceiver(BroadcastReceiver r){assert r==listener;listener=null;}
    <T>T getSystemService(Class<T> key){
        if(key==KeyguardManager.class && denyLockQuery)throw new SecurityException();
        return key.cast(key==PowerManager.class ? new PowerManager():new KeyguardManager(locked));
    }
}
class Context {static int RECEIVER_NOT_EXPORTED=4;}
class Build {static class VERSION {static int SDK_INT=35;}}
class SystemClock {static long now=100; static long elapsedRealtime(){return now;} static long uptimeMillis(){return now;}}
class PowerManager {boolean isInteractive(){return true;}}
record KeyguardManager(boolean locked){boolean isKeyguardLocked(){return locked;}boolean isDeviceLocked(){return locked;}}
class IntentFilter {IntentFilter(String s){}void addAction(String s){}}
record Intent(String getAction){static final String ACTION_SCREEN_OFF="off",ACTION_SCREEN_ON="on",ACTION_USER_PRESENT="present";}
abstract class BroadcastReceiver {public abstract void onReceive(Context context,Intent intent);}
class JSONException extends Exception {}
class JSONObject {
    Map<String,Object> values=new TreeMap<>();
    JSONObject put(String k,Object v)throws JSONException {values.put(k,v);return this;}
    public String toString(){return values.toString();}
}
""" + clock + """
class Lifecycle extends Activity {
    int profileSession=1;
    boolean running=true,leavingForLaunch;
    PlayClock clock=new PlayClock(this);
    Lifecycle hardware=this;
    int endedSessions;
    void endGame(){endedSessions++;}
    String display="auto";
    List<String> events=new ArrayList<>();
    void emit(String type,String value){events.add(profileSession+":"+type+":"+value);}
    void failLaunch(String token,String message){emit("error",token);}
    boolean isDestroyed(){return false;}
    void card(String title,String system,Object cover){assert title.isEmpty()&&cover==null;}
    void mode(String style){}
    void routeScreens(){}
""" + section('private static final long HANDOFF_MS=', 'private void failLaunch(') + section(
    'private final Runnable handoffTimeout=', '// Called only for explicit launch commands.') + """
    void change(){
        int before=endedSessions;
""" + section('++profileSession;', '++sequence;') + """
        assert endedSessions==before+1 : "Profile change kept the old companion";
    }
    void launch(String id){
        int session=profileSession;
        String token="launch-"+id;
""" + section('dispatching=true;', 'if(dual)hardware.mode') + """
        boolean companion=!id.startsWith("Dual");
""" + section('companionPending=companion;', 'uiThread.removeCallbacks(handoffTimeout);') + """
    }
    boolean leave(){
""" + section('boolean departed=dispatching', 'running=false;') + section(
    'boolean game=departed', '// Let a stopped Home') + """
        clock.pause();
        return game;
    }
    void resume(){
""" + section('JSONObject session=clock.resume();', 'if(web!=null)web.onResume();') + """
    }
    void check(){
        launch("First");leave();SystemClock.now+=5000;
        change();
        boolean released=listener==null;
        resume();
        assert events.equals(List.of("1:departed:launch-First")) : "Wrong profile credited: "+events;
        assert released && listener==null;
        events.clear();

        launch("Second");change();
        assert dispatching && gameHandoff==0;
        leave();SystemClock.now+=3000;resume();
        assert listener==null && events.isEmpty() : "Late departure: "+events;

        launch("Third");change();handoffTimeout.run();
        assert !dispatching && events.isEmpty();
        launch("Fourth");handoffTimeout.run();
        assert events.equals(List.of("4:error:launch-Fourth"));
        events.clear();

        // Delay the Handler callback past the deadline, as when the device
        // slept or onPause was queued behind other work on the main thread.
        for(String id : List.of("Late", "Dual late", "")){
            launch(id);
            SystemClock.now+=10001;
            assert !leave() && !leavingForLaunch && listener==null;
            handoffTimeout.run();
            SystemClock.now+=72000;
            resume();
            assert events.equals(List.of("4:error:launch-"+id)) : events;
            events.clear();
        }
        for(String id : List.of("Dual fresh","Fresh single")){
            launch(id);
            SystemClock.now+=10000;
            assert leave()==!id.startsWith("Dual");
            assert leavingForLaunch;
            SystemClock.now+=2000;
            resume();
            assert events.equals(List.of("4:departed:launch-"+id,
                "4:playtime:{id="+id+", seconds=2}")) : events;
            events.clear();
        }

        // A callback from yesterday's title cannot stop today's timer.
        launch("Old");leave();
        BroadcastReceiver previous=listener;
        SystemClock.now+=86_400_001;
        previous.onReceive(this,new Intent("on"));
        assert listener==null;
        resume();
        assert events.equals(List.of("4:departed:launch-Old"));
        events.clear();

        launch("Next");leave();
        previous.onReceive(this,new Intent("off"));
        SystemClock.now+=2100;
        resume();
        assert events.equals(List.of("4:departed:launch-Next","4:playtime:{id=Next, seconds=2}")) : events;
        events.clear();

        launch("Uncertain");leave();
        listener.onReceive(this,new Intent("off"));
        denyLockQuery=true;
        listener.onReceive(this,new Intent("on"));
        denyLockQuery=false;
        assert listener==null;
        SystemClock.now+=5000;
        resume();
        assert events.equals(List.of("4:departed:launch-Uncertain"));
        events.clear();

        Build.VERSION.SDK_INT=29;
        locked=true;
        launch("Locked");leave();
        SystemClock.now+=3000;
        locked=false;
        listener.onReceive(this,new Intent("present"));
        SystemClock.now+=1300;
        resume();
        assert events.equals(List.of("4:departed:launch-Locked","4:playtime:{id=Locked, seconds=1}")) : events;
        events.clear();
        Build.VERSION.SDK_INT=35;

        launch("Fresh");leave();SystemClock.now+=4200;
        listener.onReceive(this,new Intent("off"));SystemClock.now+=9000;
        listener.onReceive(this,new Intent("on"));SystemClock.now+=1100;
        resume();resume();
        assert listener==null;
        assert events.equals(List.of("4:departed:launch-Fresh","4:playtime:{id=Fresh, seconds=5}")) : events;
        events.clear();
        launch("");leave();SystemClock.now+=5000;resume();
        assert events.equals(List.of("4:departed:launch-")) && listener==null;
    }
    public static void main(String[] args){new Lifecycle().check();}
}
"""
with TemporaryDirectory() as tmp:
    (Path(tmp)/'Lifecycle.java').write_text(probe)
    run(['javac','Lifecycle.java'],cwd=tmp,check=True)
    run(['java','-ea','Lifecycle'],cwd=tmp,check=True)
print('PASS elapsed handoff limits, companion policy, profile-owned clock, late departure, profile timeout, sleep exclusion, stale receiver, unavailable lock state and next launch')

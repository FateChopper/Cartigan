"""Run the production notification counter against Java doubles. No real notifications."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess

src = (Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home/Inbox.java').read_text()
watch = src[src.index('    private static CountWatch watch;'):src.index('    static void show(')]
guards = src[src.index('    private static boolean locked'):src.index('    private static String text')]
assert 'if (watch != null) watch.schedule();' in src
assert all(x not in watch for x in ['.getNotification(', '.getPackageName(', '.getKey(', 'Log.', 'getSharedPreferences', 'FileOutputStream'])
code = '''
import java.lang.ref.WeakReference;
import java.util.*;
import java.util.concurrent.Executor;
import java.util.function.IntConsumer;
class Inbox {
    static WeakReference<Inbox> listener = new WeakReference<>(null);
    static class Handler {
        static final List<Runnable> jobs = new ArrayList<>();
        static final List<Runnable> deliveries = new ArrayList<>();
        void post(Runnable r){deliveries.add(r);}
        boolean postDelayed(Runnable r, long ms){jobs.add(r);return true;}
        void removeCallbacks(Runnable r){jobs.remove(r);}
        static void tick(){
            assert jobs.size()==1;jobs.remove(0).run();
            if(!work.isEmpty())work.remove(0).run();
            if(!deliveries.isEmpty())deliveries.remove(0).run();
        }
    }
    static List<Runnable> work=new ArrayList<>();
    static Executor worker=work::add;
    static class Activity {
        boolean done;
        KeyguardManager lock = new KeyguardManager();
        NotificationManager nm = new NotificationManager();
        boolean isDestroyed(){return done;}
        boolean isFinishing(){return false;}
        <T> T getSystemService(Class<T> type){return type.cast(type==KeyguardManager.class?lock:nm);}
    }
    static class KeyguardManager {
        boolean locked,screen;
        boolean isDeviceLocked(){return locked;}
        boolean isKeyguardLocked(){return screen;}
    }
    record ComponentName(Activity a,Class<?> type){}
    static class NotificationManager {
        boolean grant;
        boolean isNotificationListenerAccessGranted(ComponentName c){return grant;}
    }
    static class Process {static Integer myUserHandle(){return 0;}}
    record StatusBarNotification(int getUser){}
    StatusBarNotification[] items;
    int reads;
    boolean revoked;
    StatusBarNotification[] getActiveNotifications(){
        reads++;
        if(revoked)throw new SecurityException();
        return items;
    }
''' + watch.replace('android.os.Looper.getMainLooper()', '').replace('android.os.Handler','Handler') + guards + '''
    public static void main(String[] args){
        Activity host = new Activity(), other = new Activity();
        List<Integer> results = new ArrayList<>();
        Inbox service = new Inbox();
        watchCount(host,worker,results::add);
        assert results.remove(0)==-1;
        listener=new WeakReference<>(service);
        watch.schedule();Handler.tick();
        assert results.remove(0)==-1 && service.reads==0;
        host.nm.grant=true;
        host.lock.locked=true;
        watch.schedule();Handler.tick();
        assert results.remove(0)==-1 && service.reads==0;
        host.lock.locked=false;host.lock.screen=true;
        watch.schedule();Handler.tick();
        assert results.remove(0)==-1 && service.reads==0;
        host.lock.screen=false;
        watch.schedule();Handler.tick();
        assert results.remove(0)==-1;
        service.items=new StatusBarNotification[]{new StatusBarNotification(10)};
        watch.schedule();Handler.tick();
        assert results.remove(0)==0;
        service.items=new StatusBarNotification[]{new StatusBarNotification(10),new StatusBarNotification(0)};
        watch.schedule();watch.schedule();stopCount(other);Handler.tick();
        assert results.remove(0)==1;
        // Opening never reads notifications synchronously. Closing a panel
        // before its queued read runs cancels even the system call.
        int reads=service.reads;
        watchCount(host,worker,results::add);
        assert service.reads==reads && work.size()==1 && results.isEmpty();
        stopCount(host);work.remove(0).run();
        assert service.reads==reads && Handler.deliveries.isEmpty();
        // Late delivery after replacement and a newer event must be ignored.
        watchCount(host,worker,results::add);
        work.remove(0).run();
        watchCount(other,worker,results::add);
        Handler.deliveries.remove(0).run();assert results.isEmpty();
        stopCount(other);work.remove(0).run();
        watchCount(host,worker,results::add);
        work.remove(0).run();watch.schedule();
        Handler.deliveries.remove(0).run();assert results.isEmpty();
        Handler.tick();assert results.remove(0)==1;
        service.revoked=true;
        watch.schedule();Handler.tick();
        assert results.remove(0)==-1;
        listener.clear();watch.schedule();Handler.tick();
        assert results.remove(0)==-1;
        watch.schedule();Runnable stale=watch;
        stopCount(host);stale.run();
        assert results.isEmpty() && Handler.jobs.isEmpty() && watch==null;
        watchCount(host,worker,results::add);watch.schedule();
        watchCount(other,worker,results::add);
        assert results.equals(List.of(-1,-1)) && Handler.jobs.isEmpty();
        other.done=true;watch.schedule();Handler.tick();
        assert watch==null && results.size()==2;
    }
}
'''
with TemporaryDirectory() as tmp:
    path=Path(tmp)/'Inbox.java'
    path.write_text(code)
    subprocess.run(['java','-ea',str(path)],check=True)
print('Inbox count Java doubles passed: opt-in, lock screen, personal profile, unavailable, revocation, disconnect, burst updates, stop and host replacement.')

"""Exercise the production AlphaUpdates state machine with deterministic Android doubles."""
from pathlib import Path
import re
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
source = (root / "app/src/main/java/dev/thor/home/AlphaUpdates.java").read_text()
source = re.sub(r"(?m)^(?:package [\w.]+|import (?:android|org\.json|java\.util\.concurrent)\.[\w.]+);", "", source)
source = source.replace("android.content.pm.", "").replace("System.currentTimeMillis()", "Clock.now")

fixture = r"""
class Clock {
    static long now = 1_800_000_000_000L;
    static final Deque<Runnable> main = new ArrayDeque<>(), worker = new ArrayDeque<>();
    static final Map<Runnable,Long> timers = new HashMap<>();
    static void drain() {
        for (int n=0; !main.isEmpty() || !worker.isEmpty(); n++) {
            assert n < 20 : "callback loop";
            (main.isEmpty() ? worker : main).remove().run();
        }
    }
    static void advance(long delay) {
        assert timers.size()==1 : timers;
        Runnable tick = timers.keySet().iterator().next();
        assert timers.remove(tick)==delay;
        now+=delay;
        tick.run();
    }
}
class Looper { static Looper getMainLooper(){return new Looper();} }
class Handler {
    Handler(Looper ignored){}
    void post(Runnable r){Clock.main.add(r);}
    void postDelayed(Runnable r,long delay){assert delay>0; Clock.timers.put(r,delay);}
    void removeCallbacks(Runnable r){Clock.timers.remove(r);}
}
interface ExecutorService {void execute(Runnable r);}
class Executors {static ExecutorService newSingleThreadExecutor(){return Clock.worker::add;}}
class JSONException extends Exception {}
class JSONObject {
    static Map<String,Object> emitted;
    final Map<String,Object> fields = new HashMap<>();
    JSONObject put(String key,Object value) throws JSONException {fields.put(key,value);return this;}
    public String toString(){emitted=Map.copyOf(fields);return "snapshot";}
}
class SharedPreferences {
    final Map<String,Object> data = new HashMap<>();
    boolean getBoolean(String k,boolean d){return (boolean)data.getOrDefault(k,d);}
    long getLong(String k,long d){return (long)data.getOrDefault(k,d);}
    int getInt(String k,int d){return (int)data.getOrDefault(k,d);}
    String getString(String k,String d){return (String)data.getOrDefault(k,d);}
    SharedPreferences edit(){return this;}
    SharedPreferences putLong(String k,long v){data.put(k,v);return this;}
    SharedPreferences putInt(String k,int v){data.put(k,v);return this;}
    SharedPreferences putString(String k,String v){data.put(k,v);return this;}
    SharedPreferences putBoolean(String k,boolean v){data.put(k,v);return this;}
    void apply(){}
}
class Context {static final int MODE_PRIVATE=0;}
class PackageInfo {
    String versionName="0.0.3-alpha";
    long getLongVersionCode(){return 373;}
}
class PackageManager {
    static class NameNotFoundException extends Exception {}
    PackageInfo getPackageInfo(String id,int flags) throws NameNotFoundException{return new PackageInfo();}
}
class Activity extends Context {
    static final int RESULT_OK=-1;
    final SharedPreferences prefs = new SharedPreferences();
    String id="dev.thor.cartiganpreview316", expected;
    boolean focus=true,finishing,allowed,denied,broken,reject;
    int verified,ticket,rotations,permissions,installs;
    SharedPreferences getSharedPreferences(String name,int mode){
        assert name.equals("cartigan.updates") && mode==MODE_PRIVATE;
        return prefs;
    }
    String getPackageName(){return id;}
    PackageManager getPackageManager(){return new PackageManager();}
    boolean hasWindowFocus(){return focus;}
    boolean isFinishing(){return finishing;}
}
class ReleaseFeed {
    enum Channel {
        ALPHA,REVIEW,DISABLED;
        static Channel forPackage(String id){
            return switch(id){
                case "dev.thor.cartiganpreview316" -> ALPHA;
                case "dev.thor.cartiganreview353" -> REVIEW;
                default -> DISABLED;
            };
        }
    }
    static class Notice extends IOException {Notice(String s){super(s);}}
    static class Listing {
        ReleaseFeed latest;
        boolean separateEdition;
    }
    static Listing listing;
    static IOException error;
    static int scans;
    static Channel channel;
    static Listing scan(Channel c) throws IOException {
        scans++; channel=c;
        if(error!=null)throw error;
        return listing;
    }
    final String tag;
    final int revision;
    boolean fail;
    int downloads;
    ReleaseFeed(String tag,int revision){this.tag=tag;this.revision=revision;}
    String version(){return tag.substring(1).replace("-review","");}
    void download(File target) throws IOException {
        downloads++;
        if(fail)throw new IOException("private-path");
    }
}
class UpdateInstaller {
    static final int PERMISSION_REQUEST=8421, INSTALL_REQUEST=8422;
    static class Rejected extends IOException {Rejected(){super("Different signing key.");}}
    static File file(Activity a){return new File("test.apk");}
    static void verify(Activity a,File f,int rev,String version) throws Rejected {
        assert f.equals(file(a));
        a.verified++; a.expected=version;
        if(a.reject)throw new Rejected();
        a.ticket=rev;
    }
    static boolean reusable(Activity a,int rev){return rev>0 && a.ticket==rev;}
    static boolean renew(Activity a,int rev){
        if(!reusable(a,rev))return false;
        a.rotations++;
        return true;
    }
    static boolean allowed(Activity a){
        if(a.denied)throw new SecurityException("private-path");
        return a.allowed;
    }
    static void permission(Activity a){a.permissions++;}
    static void install(Activity a,int rev) throws IOException {
        assert a.allowed;
        if(a.broken || !reusable(a,rev))throw new IOException("private-path");
        a.installs++;
    }
    static void clear(Activity a){a.ticket=0;}
}
class Test {
    static final long DAY=86_400_000L, HOUR=3_600_000L;
    static final int PERMISSION=UpdateInstaller.PERMISSION_REQUEST, INSTALL=UpdateInstaller.INSTALL_REQUEST;
    final Activity a=new Activity();
    final AlphaUpdates updates;
    final ReleaseFeed next=new ReleaseFeed("v0.0.4",355);
    Map<String,Object> ui;
    int notices,events;

    Test(){this("dev.thor.cartiganpreview316");}
    Test(String id){
        assert Clock.main.isEmpty() && Clock.worker.isEmpty() && Clock.timers.isEmpty();
        ReleaseFeed.scans=0; ReleaseFeed.error=null;
        ReleaseFeed.listing=new ReleaseFeed.Listing();
        ReleaseFeed.listing.latest=next;
        a.id=id;
        updates=new AlphaUpdates(a,(type,value)->{
            assert type.equals("updates") && value.equals("snapshot");
            ui=JSONObject.emitted;
            assert !ui.toString().contains("private-path");
            if(flag("notify"))notices++;
            events++;
        });
        updates.resume(); Clock.drain();
        assert ui.get("revision").equals(352L);
    }
    boolean flag(String key){return Boolean.TRUE.equals(ui.get(key));}
    void expect(String phase,String text){
        assert phase.equals(ui.get("phase")) && ui.get("message").toString().contains(text) : ui;
        assert flag("busy")==Set.of("checking","downloading","installing").contains(phase);
    }
    void send(String... actions){for(String s:actions)updates.action(s);}
    void run(String action){send(action);Clock.drain();}
    void finish(){
        updates.close();
        assert Clock.timers.isEmpty();
    }
    void listing(){
        run("toggle"); assert !flag("auto") && Clock.timers.isEmpty();
        run("toggle"); assert flag("auto");
        ReleaseFeed.error=new ReleaseFeed.Notice("GitHub is offline.");
        Clock.advance(1000); Clock.drain();
        expect("failed","offline");
        assert ui.get("checked").equals(0L) && a.prefs.getLong("due",0)==Clock.now+HOUR;
        ReleaseFeed.error=new IOException("private-path");
        Clock.advance(HOUR); Clock.drain(); expect("failed","Try again");
        ReleaseFeed.error=null;
        ReleaseFeed.listing.latest=null;
        ReleaseFeed.listing.separateEdition=true;
        run("check"); expect("idle","No public Alpha"); expect("idle","install separately");
        ReleaseFeed.listing.latest=new ReleaseFeed("v0.0.2",351);
        run("check"); expect("idle","newer than");
        ReleaseFeed.listing.latest=new ReleaseFeed("v0.0.3",352);
        run("check"); expect("idle","latest Alpha");
        assert ui.get("latestRevision").equals(352) && ui.get("checked").equals(Clock.now);
        assert a.prefs.getLong("due",0)==Clock.now+DAY;
        assert a.installs==0 && a.verified==0;
        finish();
    }
    void disabled(){
        send("toggle","check","download","install","state");
        assert !flag("auto") && !flag("supported") && Clock.timers.isEmpty();
        assert ReleaseFeed.scans==0 && Clock.worker.isEmpty();
        finish();
    }
    void manual(){
        a.focus=false; send("check","toggle"); a.focus=true;
        a.finishing=true; send("check"); a.finishing=false;
        send("install","discard","download");
        assert Clock.worker.isEmpty() && flag("auto");
        send("check","check","install","download","toggle");
        expect("checking","GitHub"); assert flag("auto") && Clock.worker.size()==1;
        Clock.drain(); expect("available","available");
        assert ReleaseFeed.scans==1 && next.downloads==0 && a.verified==0;
        next.fail=true; run("download"); expect("failed","Try again");
        next.fail=false; a.reject=true; run("download"); expect("failed","signing key");
        assert next.tag.equals(ui.get("available")) && notices==0 && a.ticket==0;
        a.reject=false;
        send("download","check","download","discard","install","toggle");
        expect("downloading",next.tag); assert Clock.worker.size()==1;
        Clock.drain(); expect("ready","Verified");
        assert a.ticket==355 && a.expected.equals("0.0.4-alpha") && a.installs==0;
        assert notices==1 && next.downloads==3 && flag("auto");
        send("discard","discard","install"); expect("available","removed");
        assert a.ticket==0 && notices==1;
        run("download"); assert a.ticket==355 && notices==2;
        a.ticket=0; send("install"); expect("available","expired");
        assert a.permissions==0 && a.installs==0 && notices==2;
        finish();
    }
    void focusLoss(){
        // The notification shade can take focus without pausing the activity.
        // Home must receive an acknowledgement to clear the pending selection.
        int before=events;
        a.focus=false;
        send("check","toggle");
        assert events==before+2 : "unanswered command during focus loss";
        assert flag("auto") && Clock.worker.isEmpty() && ReleaseFeed.scans==0;
        a.focus=true;
        Clock.drain();
        assert events==before+2 && ReleaseFeed.scans==0 : "replayed rejected check";
        send("check"); // A new deliberate selection works without resuming.
        before=events;
        send("toggle");
        assert events==before+1 && flag("busy") && flag("auto") && Clock.worker.size()==1;
        Clock.drain();
        before=events;
        a.focus=false;
        send("download");
        assert events==before+1 && next.downloads==0 && Clock.worker.isEmpty();
        a.focus=true;
        run("download");
        assert a.ticket==355 && next.downloads==1 && notices==1;
        before=events;
        a.focus=false;
        send("install","discard");
        assert events==before+2 && a.ticket==355 && notices==1;
        a.focus=true;
        Clock.drain();
        assert a.permissions==0 && a.installs==0 && a.ticket==355;
        send("download"); // Stale tile after completion should also resolve.
        assert events==before+3 && next.downloads==1 && a.ticket==355;
        a.finishing=true;
        send("install");
        assert events==before+3 && a.permissions==0;
        finish();
    }
    void permission(){
        run("check"); run("download");
        assert !updates.result(88,0);
        send("install","install","toggle","discard");
        expect("installing","Android"); assert a.permissions==1;
        assert updates.result(INSTALL,Activity.RESULT_OK);
        expect("installing","Android"); assert a.ticket==355;
        assert updates.result(PERMISSION,0); expect("ready","permission is off");
        send("install"); a.denied=true;
        updates.result(PERMISSION,0); expect("ready","retry"); a.denied=false;
        send("install"); a.allowed=true;
        updates.result(PERMISSION,0); updates.result(PERMISSION,0);
        assert a.installs==1;
        int previous=a.rotations;
        updates.result(INSTALL,0); updates.result(INSTALL,0);
        expect("ready","canceled");
        assert a.rotations==previous+1 && notices==1;
        a.broken=true; send("install"); expect("ready","retry"); a.broken=false;
        assert notices==1 && a.ticket==355 && next.downloads==1;
        a.allowed=false; send("install");
        a.ticket=0; a.allowed=true; updates.result(PERMISSION,0);
        expect("available","expired");
        run("download"); send("install","install"); assert a.installs==2;
        assert updates.result(INSTALL,Activity.RESULT_OK);
        expect("idle","accepted"); assert a.ticket==0 && notices==2;
        updates.result(PERMISSION,0); updates.result(INSTALL,0);
        assert a.installs==2 && notices==2;
        finish();
    }
    void background(){
        Clock.advance(12_000); expect("checking","GitHub");
        updates.pause(); int before=events;
        send("install","toggle","check"); Clock.drain();
        assert before==events && a.ticket==355 && next.downloads==1 && a.installs==0;
        updates.resume(); Clock.drain(); expect("ready","Verified");
        assert notices==1; send("state"); updates.pause(); updates.resume(); Clock.drain();
        Clock.advance(12_000); Clock.drain();
        assert notices==1 && ReleaseFeed.scans==1 && a.installs==0;
        updates.pause(); a.ticket=0; updates.resume(); Clock.drain();
        expect("available","expired"); assert notices==1;
        finish();
    }
    void stale(boolean download){
        send("check");
        if(download){Clock.drain();send("download");}
        Clock.worker.remove().run();
        int before=events;
        finish(); Clock.drain();
        send("check","state","install");
        assert events==before && notices==0 && a.installs==0 && Clock.worker.isEmpty();
    }
    void review(){
        ReleaseFeed.listing.latest=new ReleaseFeed("v0.0.4-review",355);
        run("check");run("download");
        assert flag("review") && ReleaseFeed.channel==ReleaseFeed.Channel.REVIEW;
        assert a.verified==1 && a.expected==null && a.ticket==355;
        finish();
    }
    public static void main(String[] args){
        new Test().listing(); new Test("dev.thor.cartigantest").disabled();
        new Test().manual(); new Test().focusLoss(); new Test().permission(); new Test().background();
        new Test().stale(false); new Test().stale(true);
        new Test("dev.thor.cartiganreview353").review();
        System.out.println("PASS update scheduling, focus loss without replay, privacy, manual download, permission, install retry, stale results and notices");
    }
}
"""

with tempfile.TemporaryDirectory() as temp:
    path = Path(temp) / "AlphaUpdates.java"
    path.write_text("import java.util.*;\n" + source + fixture)
    subprocess.run(["javac", "--release", "17", path], check=True)
    subprocess.run(["java", "-ea", "-cp", temp, "Test"], cwd=temp, check=True)

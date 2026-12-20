"""Exercise the real gameplay app handoff, including denied and changing displays."""
from pathlib import Path
from subprocess import run
from tempfile import TemporaryDirectory

root = Path(__file__).resolve().parents[1] / 'app/src/main/java/dev/thor/home'
source = (root / 'Hardware.java').read_text()
launch = source[source.index('    private boolean launchCompanionApp('):source.index('    private void openPanel(')]
app = (root / 'PlayApps.java').read_text()
methods = app[app.index('    void close()'):app.index('    private final BaseAdapter tiles')]
methods = methods.replace('Executors.newSingleThreadExecutor()', 'new Queue()')
java = """
import java.util.*;

class PlayAppsTest {
    static class android {
        static class content { static class Intent {} }
        static class app {
            static class ActivityOptions {
                int display=-1;
                static ActivityOptions makeBasic(){return new ActivityOptions();}
                ActivityOptions setLaunchDisplayId(int id){display=id;return this;}
                int toBundle(){return display;}
            }
            static class ActivityManager {
                boolean isActivityStartAllowedOnDisplay(PlayAppsTest host,int id,Intent app){
                    assert id==4;
                    host.checked=app;
                    host.lower=host.after;
                    return host.allowed;
                }
            }
        }
    }
    static class Intent extends android.content.Intent {}
    static class Display { static int DEFAULT_DISPLAY=0; }
    boolean hidden, allowed=true, available=true, session=true, shown=true, reject;
    int lower=4, after=4, starts, releases;
    Intent checked;
    PlayAppsTest host=this, companion=this, gamePanel=this;
    boolean canUseCompanion(){return available;}
    boolean inSession(){return session;}
    boolean isShown(){return shown;}
    PlayAppsTest getDisplay(){return this;}
    int getDisplayId(){return lower;}
    int lowerDisplayId(){return lower;}
    android.app.ActivityManager getSystemService(Class<?> c){return new android.app.ActivityManager();}
    void startActivity(Intent app,int id){
        assert id==4 && checked==app;
        starts++;
        if(reject)throw new SecurityException();
    }
    void releasePanel(){assert hidden;releases++; close();}
""" + launch.replace('android.content.Intent app', 'Intent app') + """
    static class PocketApps { static class Entry {} }
    List<PocketApps.Entry> entries=Collections.emptyList();
    static class Queue extends ArrayDeque<Runnable>{
        void execute(Runnable r){add(r);}
        void shutdownNow(){clear();}
        void step(){remove().run();}
    }
    Queue worker, ui=new Queue();
    List<PocketApps.Entry> list(){return List.of(new PocketApps.Entry());}
    Intent resolve(PocketApps.Entry entry){return new Intent();}
    void post(Runnable callback){ui.add(callback);}
    int epoch;
    boolean launching;
    PlayAppsTest catalog=this, notice=this, tiles=this;
    java.util.function.Predicate<Intent> launch=this::launchCompanionApp;
    int GONE=8, VISIBLE=0;
    void setVisibility(int v){shown=v==VISIBLE;}
    void setText(String s){}
    boolean active(int token){return token==epoch && shown;}
    void notifyDataSetChanged(){}
    void notifyDataSetInvalidated(){}
""" + methods + """
    void load(){showApps();worker.step();ui.step();}
    void tap(){open(entries.get(0));worker.step();}
    public static void main(String[] args) {
        for(int i=0;i<10;i++){
            PlayAppsTest t=new PlayAppsTest();t.load();t.tap();
            switch(i){
                case 0:t.close();break;
                case 1:t.session=false;break;
                case 2:t.shown=false;break;
                case 3:t.available=false;break;
                case 4:t.allowed=false;break;
                case 5:t.after=5;break;
                case 6:t.after=-1;break;
                case 7:t.lower=0;break;
                case 8:t.reject=true;break;
                case 9:t.close();t.showApps();break;
            }
            t.ui.step();
            assert t.starts==(i==8 ? 1 : 0) && !t.hidden && t.releases==0;
        }
        PlayAppsTest t=new PlayAppsTest();
        t.showApps(); t.worker.step(); t.close(); t.showApps(); t.ui.step();
        assert t.entries.isEmpty();
        t.worker.step();t.ui.step();t.tap();t.open(t.entries.get(0));
        assert t.worker.isEmpty();
        t.ui.step();
        assert t.hidden && t.starts==1 && t.releases==1 && t.worker==null;
        System.out.println("PASS gameplay app launch, canceled tabs, duplicate taps, blocked and changing lower displays");
    }
}
"""
with TemporaryDirectory() as tmp:
    path = Path(tmp) / 'PlayAppsTest.java'
    path.write_text(java)
    run(['java', '-ea', path], check=True)

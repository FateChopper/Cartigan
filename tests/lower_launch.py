"""Run the actual Android lower-display command with controllable system doubles."""
from pathlib import Path
from subprocess import run
from tempfile import TemporaryDirectory

src = (Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home/MainActivity.java').read_text()
methods = src[src.index('private void openLower('):src.index('void mediaClosed()')]
java = """
import java.util.ArrayList;
import java.util.List;

class Lower {
    static class Intent {
        static final int FLAG_ACTIVITY_NEW_TASK=0x10000000;
        int flags;
        Intent addFlags(int mask){ flags |= mask; return this; }
    }
    static class android {
        static class app {
            static class ActivityManager {
                boolean isActivityStartAllowedOnDisplay(Lower owner,int id,Intent app){
                    assert id==4 && app.flags==Intent.FLAG_ACTIVITY_NEW_TASK;
                    owner.checked=app;
                    return owner.allowed;
                }
            }
            static class ActivityOptions {
                int id=-1;
                static ActivityOptions makeBasic(){ return new ActivityOptions(); }
                ActivityOptions setLaunchDisplayId(int d){ id=d; return this; }
                int toBundle(){ return id; }
            }
        }
    }
    Lower hardware=this,media=this;
    Object web=new Object(), pad;
    String display="auto";
    List<String> modes=new ArrayList<>();
    boolean running=true, ready=true, focus=true, allowed=true;
    boolean dispatching, homeChooserOpen, busy, nativeStartup, rendererLost, finishing, reject;
    int panel=4, afterRelease=4, starts, errors, queries;
    Intent checked;

    boolean active(){return busy;}
    boolean isFinishing(){return finishing;}
    boolean hasWindowFocus(){return focus;}
    Lower getPackageManager(){return this;}
    String getPackageName(){return "home";}
    Intent getLaunchIntentForPackage(String pkg){
        queries++;
        return pkg.equals("missing") ? null : new Intent();
    }
    int lowerDisplayId(){return panel;}
    android.app.ActivityManager getSystemService(Class<?> key){
        return new android.app.ActivityManager();
    }
    void mode(String value){
        modes.add(value);
        if("off".equals(value))panel=afterRelease;
    }
    void startActivity(Intent app,int id){
        assert id==4 && app==checked && modes.equals(List.of("off"));
        starts++;
        if(reject)throw new SecurityException();
    }
    void emit(String kind,String message){
        assert kind.equals("error") && !message.isEmpty();
        errors++;
    }
""" + methods + """
    public static void main(String[] args){
        Lower stale=new Lower();
        stale.running=false; stale.openLower("app"); stale.running=true;
        stale.ready=false; stale.openLower("app"); stale.ready=true;
        stale.focus=false; stale.openLower("app"); stale.focus=true;
        stale.dispatching=true; stale.openLower("app"); stale.dispatching=false;
        stale.busy=true; stale.openLower("app"); stale.busy=false;
        stale.homeChooserOpen=true; stale.openLower("app"); stale.homeChooserOpen=false;
        stale.finishing=true; stale.openLower("app"); stale.finishing=false;
        stale.pad=new Object(); stale.openLower("app");
        assert stale.queries==0 && stale.modes.isEmpty() && stale.starts==0;
        Lower unavailable=new Lower();
        unavailable.openLower("home");
        unavailable.openLower("missing");
        unavailable.allowed=false; unavailable.openLower("app");
        unavailable.allowed=true; unavailable.panel=-1; unavailable.openLower("app");
        assert unavailable.modes.isEmpty() && unavailable.errors==4 && unavailable.starts==0;
        for(String mode:List.of("auto","handheld","tv","off")){
            for(int panel:new int[]{-1,7,4}){
                Lower h=new Lower();
                h.display=mode;
                h.afterRelease=panel;
                h.reject=true;
                h.openLower("app");
                assert h.errors==1 && h.starts==(panel==4 ? 1 : 0);
                assert h.modes.equals(List.of("off",mode)) : h.modes;
            }
            Lower ok=new Lower();
            ok.display=mode;
            ok.openLower("app");
            assert ok.starts==1 && ok.errors==0 && ok.modes.equals(List.of("off"));
        }
    }
}
"""
with TemporaryDirectory() as temp:
    source=Path(temp)/'Lower.java'
    source.write_text(java)
    run(['java','-ea',str(source)],check=True)
print('PASS lower app handoff, stale picker, rejected starts, display changes and mode rollback')

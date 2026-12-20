"""Run the actual Native Home entry methods and LaunchGate with host dialog doubles."""
from pathlib import Path
import subprocess, tempfile
src=Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
host=(src/'MainActivity.java').read_text()
gate=(src/'LaunchGate.java').read_text().split('package dev.thor.home;')[1]
def snippet(first,after):
    return host[host.index(first):host.index(after,host.index(first))]
methods=(snippet('private ConsoleDialog healthDialog;', 'private WebView web, stage;')
       +snippet('private void showNativeHome()', 'private void presentActions(')).replace('android.widget.Toast','Toast')
assert 'else if(nativeStartup)showNativeHome();' in host
assert 'pad.actions(lost' in host and 'this::retryLauncher' in host
assert 'Open full library once' in (src/'LaunchPanel.java').read_text()
java="""
import java.util.function.Consumer;
import java.util.function.BiConsumer;
class Test {
    static class Toast {
        static final int LENGTH_SHORT=0;
        static Toast makeText(Object host,String text,int time){return new Toast();}
        void show(){}
    }
    static class StartupRecord {
        boolean mode,retry;
        boolean needsRetry(){return retry;}
        String nextStart(boolean light){return light ? "Next startup · Native Home" :
            retry ? "Recovery first · Choose Retry Cartigan" : "Next startup · Full library";}
        int writes;
        boolean nativeHome(){return mode;}
        void nativeHome(boolean enabled){mode=enabled;writes++;}
    }
    static class ConsoleDialog {
        String label, message;
        boolean cancel;
        Consumer<ConsoleDialog> dismiss;
        BiConsumer<ConsoleDialog,Integer> click;
        void setOnDismissListener(Consumer<ConsoleDialog> fn){dismiss=fn;}
        void show(){}
        void focusCancel(){cancel=true;}
        void close(){dismiss.accept(this);}
        void choose(){close();click.accept(this,-3);}
        static class Builder {
            ConsoleDialog view=new ConsoleDialog();
            Builder(Test host){}
            Builder setTitle(String text){return this;}
            Builder setMessage(String text){view.message=text;return this;}
            Builder setNegativeButton(String text,Object click){assert text.equals("Close");return this;}
            Builder setNeutralButton(String text,BiConsumer<ConsoleDialog,Integer> click){
                view.label=text;view.click=click;return this;
            }
            ConsoleDialog create(){return view;}
        }
    }
    boolean running=true,focused=true,done,nativeStartup,interrupted;
    int panels,lookups,stops,headers;
    LaunchGate entrance=new LaunchGate();
    Test pad=this,uiThread=this,displayHealth=this,volumeMeter=this;
    int restored;
    static class OutsideVolume {
        static void restoreMeter(Test t,Test meter){assert meter==t;t.restored++;}
    }
    Object offerApps=new Object();
    StartupRecord startup=new StartupRecord();
    String report(boolean unused){lookups++;return "OK";}
    void notice(String text){throw new AssertionError(text);}
    boolean hasWindowFocus(){return focused;}
    boolean isDestroyed(){return done;}
    boolean isFinishing(){return false;}
    void removeCallbacks(Object r){assert r==offerApps;stops++;}
    void nativeHome(){headers++;}
    void reportAyn(){assert nativeStartup && running;}
    void presentActions(boolean full){assert full;panels++;}
""" + methods + """
    void check(){
        focused=false;
        showDisplayReport();assert healthDialog==null;
        focused=true;
        showDisplayReport();
        ConsoleDialog d=healthDialog;
        assert d.cancel && d.label.equals("Start with Native Home");
        assert d.message.startsWith("Next startup · Full library");
        showDisplayReport();assert healthDialog==d;
        d.close();assert healthDialog==null && startup.writes==0;
        showDisplayReport();healthDialog.choose();
        assert startup.mode && startup.writes==1 && !nativeStartup;
        nativeStartup=true;
        int before=lookups;
        running=false;showNativeHome();assert panels==0;
        running=true;
        for(int i=0;i<8;i++)showNativeHome();
        assert restored==1 && panels==1 && headers==1 && stops==1 && entrance.canOpen();
        assert !entrance.finish() && !entrance.reveal() && entrance.routed();
        entrance.returned();assert entrance.canOpen();
        showDisplayReport();
        assert healthDialog.message.contains("WebView skipped") && lookups==before;
        assert healthDialog.label.equals("Start with full library");
        done=true;healthDialog.choose();
        assert startup.mode && startup.writes==1;
        done=false;
        startup.retry=true;
        showDisplayReport();
        assert healthDialog.message.contains("Retry Cartigan");
        healthDialog.choose();
        showDisplayReport();
        assert healthDialog.message.startsWith("Recovery first");
        healthDialog.close();
        assert !startup.mode && startup.writes==2 && nativeStartup;
        startup=null;
        showDisplayReport();assert healthDialog.click==null && healthDialog.cancel;
    }
    public static void main(String[] args){
        new Test().check();
        System.out.println("PASS Native Home preference, cancel-first, stale choice, no provider lookup, one panel, full launch and return");
    }
}
""" + gate
with tempfile.TemporaryDirectory() as tmp:
    path=Path(tmp)/'Test.java'
    path.write_text(java)
    subprocess.run(['java','-ea',str(path)],check=True)


"""Run the production page and first profile read timers with a controllable main-thread queue."""
from pathlib import Path
from tempfile import TemporaryDirectory
from subprocess import run

src = Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
code = (src/'MainActivity.java').read_text()

def section(start, end):
    first = code.index(start)
    return code[first:code.index(end, first)]

assert 'watchConnection();' in section('configureWeb();','catch(RuntimeException providerFailure)')
assert 'watchConnection();' in section('super.onResume();','if(pendingProfile!=null)')
for start, end in [
    ('case "ready":','storage.load();'),
    ('private void showRecovery()', 'presentActions(true);'),
    ('protected void onPause()', 'super.onPause();'),
    ('protected void onDestroy()', 'super.onDestroy();')
]:
    assert 'cancelConnectionWatch();' in section(start,end)
assert 'if(isDestroyed()||rendererLost)return;' in section('private final class Bridge','case "ready":')
assert 'displayHealth.missedConnection()' in section('private void showRecovery()', 'recoveryView=pad;')

assert 'displayHealth.missedProfileRead()' in section('private void showRecovery()', 'recoveryView=pad;')
on_ready = section('case "ready":', 'displayHealth.reached(DisplayHealth.Step.BRIDGE);').split('reportHome();')[1]
on_resume = section('super.onResume();', 'if(pendingProfile!=null)').split('entrance.returned();')[1]
on_delivery = section('private void emit(', '++profileSession;').split('if("profile".equals(type)){')[1]
assert 'watchProfileRead();' in section('case "ready":', 'storage.load();')
assert 'if(isDestroyed()||rendererLost)return;' in section('private void emit(', '++profileSession;')

java = """
class Test {
    static class WebView { int progress; int getProgress(){return progress;} }
    WebView web=new WebView();
    Test uiThread=this,displayHealth=this,entrance=this;
    Object desk,rescue,pad=this;
    boolean ready,nativeStartup,rendererLost,homeChooserOpen,away,finishing,destroyed,running=true;
    boolean busy(){return away;}
    boolean isFinishing(){return finishing;}
    boolean isDestroyed(){return destroyed;}
    Runnable queued;
    int losses, notices, profileSession, readTimeouts;
    void postDelayed(Runnable task,long delay){assert queued==null && delay==30000L;queued=task;}
    void removeCallbacks(Runnable task){assert queued==task;queued=null;}
    void connectionTimedOut(){notices++;}
    void profileReadTimedOut(){readTimeouts++;}
    void rendererGone(WebView owner){
        assert owner==web;
        if(readTimeouts>0)assert ready && profileSession==0 && notices==0;
        else assert !ready && notices==1;
        web=null;rendererLost=true;losses++;
    }
    void connected(){ready=true;""" + on_ready + """}
    void delivered(){""" + on_delivery + """++profileSession;}
    void resume(){running=true;""" + on_resume + """}
    void tick(){Runnable old=queued;queued=null;old.run();}
""" + section('private Runnable connectionWatch;', 'private Runnable frameLimit;') + """
    void stale(int choice){
        switch(choice){
            case 0: running=false;break;
            case 1: web=null;break;
            case 2: ready=true;break;
            case 3: nativeStartup=true;break;
            case 4: rendererLost=true;break;
            case 5: finishing=true;break;
            case 6: destroyed=true;break;
            case 7: pad=null;break;
            case 8: web=new WebView();break;
        }
    }
    static void profileRead(){
        Test slow=new Test();
        slow.watchConnection();
        slow.web.progress=30;slow.tick();assert slow.queued!=null;
        slow.web.progress=55;slow.tick();assert slow.queued!=null;
        slow.web.progress=85;slow.tick();assert slow.losses==1;
        Test stalled=new Test();
        stalled.watchConnection();stalled.web.progress=20;
        stalled.tick();stalled.tick();assert stalled.losses==1;
        Test finished=new Test();
        finished.watchConnection();finished.web.progress=100;
        finished.tick();assert finished.losses==1;
        Test a=new Test();
        a.watchConnection();Runnable page=a.queued;
        a.connected();Runnable read=a.queued;
        assert read!=null && read!=page;
        page.run();a.watchProfileRead();assert a.queued==read;
        a.cancelConnectionWatch();a.running=false;
        a.resume();Runnable resumed=a.queued;
        read.run();assert resumed!=null && resumed!=read && a.queued==resumed;
        a.delivered();assert a.queued==null;
        resumed.run();a.resume();a.delivered();a.resume();
        assert a.queued==null && a.losses==0 && a.profileSession==2;

        // A bridge can finish connecting during a pause. Start the clock on
        // return only if storage has not already delivered the first profile.
        for(int i=0;i<2;i++){
            a=new Test();a.running=false;a.connected();assert a.queued==null;
            if(i==0)a.delivered();
            a.resume();assert (a.queued!=null)==(i==1);
            if(i==1){a.tick();assert a.losses==1 && a.readTimeouts==1;}
        }
        for(int i=0;i<10;i++){
            a=new Test();a.connected();
            if(i==2)a.ready=false;
            else if(i==9)a.profileSession++;
            else a.stale(i);
            a.tick();
            assert a.queued==null && a.losses==0 && a.notices==0 && a.readTimeouts==0;
            if(i!=8){a.watchProfileRead();assert a.queued==null;}
        }
        for(int i=0;i<4;i++){
            a=new Test();a.connected();Runnable before=a.queued;
            if(i==0)a.rescue=a;if(i==1)a.desk=a;
            a.away=i==2;a.homeChooserOpen=i==3;
            a.tick();Runnable deferred=a.queued;
            assert deferred!=null && deferred!=before && a.losses==0;
            a.rescue=a.desk=null;a.away=a.homeChooserOpen=false;
            a.tick();before.run();deferred.run();a.resume();
            assert a.losses==1 && a.readTimeouts==1 && a.notices==0 && a.queued==null;
        }
        System.out.println("PASS first profile read expiry, handoff, paused delivery, stale callbacks and native ownership");
    }
    public static void main(String[] args){
        profileRead();
        for(int i=0;i<9;i++){
            Test a=new Test();a.watchConnection();a.stale(i);a.tick();
            assert a.queued==null && a.losses==0 && a.notices==0;
            if(i!=8){a.watchConnection();assert a.queued==null;}
        }
        Test a=new Test();
        for(int i=0;i<20;i++){
            a.watchConnection();Runnable prior=a.queued;
            a.cancelConnectionWatch();assert a.queued==null;
            a.watchConnection();Runnable current=a.queued;
            prior.run();assert a.queued==current && a.losses==0;
        }
        Runnable last=a.queued;
        a.cancelConnectionWatch();a.ready=true;
        last.run();a.watchConnection();
        assert a.losses==0 && a.queued==null;
        for(int i=0;i<4;i++){
            a=new Test();
            if(i==0)a.rescue=a;if(i==1)a.desk=a;
            a.away=i==2;a.homeChooserOpen=i==3;
            a.watchConnection();Runnable first=a.queued;
            a.watchConnection();a.tick();
            assert a.losses==0 && a.queued!=null && a.queued!=first;
            a.rescue=a.desk=null;a.away=a.homeChooserOpen=false;
            Runnable expired=a.queued;a.tick();first.run();expired.run();a.watchConnection();
            assert a.losses==1 && a.notices==1 && a.queued==null;
        }
        System.out.println("PASS pre-bridge expiry, canceled and stale callbacks, native ownership, pause/resume and ready");
    }
}
"""
with TemporaryDirectory() as folder:
    file = Path(folder)/'Test.java'
    file.write_text(java)
    run(['java','-ea',file],check=True)

"""Exercise the exact first-frame handoff with controlled Java callbacks.
Optional argument is the original R130 source root to reproduce both regressions.
No Android SDK or installed packages required.
"""
from pathlib import Path
from tempfile import TemporaryDirectory
from subprocess import run
import sys
def verify(root,baseline):
    src=root/'app/src/main/java/dev/thor/home'
    code=(src/'MainActivity.java').read_text()
    gate=(src/'LaunchGate.java').read_text().split('package dev.thor.home;')[1]
    start='private void showLibraryAfterDraw()' if baseline else 'private Runnable frameLimit;'
    methods=code[code.index(start):code.index('private void openPocket()')]
    if not baseline:
        resume = code[code.index('super.onResume();'):code.index('audioDsp.foreground(true);',code.index('super.onResume();'))]
        assert 'clearFrameLimit();' in resume
        assert 'clearFrameLimit();' in code[code.index('protected void onDestroy()'):]
        assert 'if(pendingProfile!=null)pendingProfile.arm();' in code
        assert 'cancelProfile();' in code[code.index('protected void onDestroy()'):]
        assert 'applyOpeningProfile(js);' in code
        assert 'finishOpening();' in code[code.index('private void openRescue()'):code.index('private void closeRescue()')]
    harness="""
import java.util.*;
class Probe {
    static class Build {static String HARDWARE="qcom";}
    static class DisplayHealth {
        enum Step {PROFILE, FRAME, VISIBLE}
        int failures;
        void reached(Step s){}
        boolean artworkDropped, missedFrame;
        void openingFailed(boolean profileApplied){failures++;missedFrame=profileApplied;}
        void artworkUnavailable(){artworkDropped=true;}
    }
    static class ViewGroup {static int FOCUS_AFTER_DESCENDANTS;}
    static class View {static int IMPORTANT_FOR_ACCESSIBILITY_AUTO;}
    static class WebView {
        abstract static class VisualStateCallback {public abstract void onComplete(long id);}
        ArrayList<VisualStateCallback> pending=new ArrayList<>();
        boolean fail,failEval;
        List<java.util.function.Consumer<String>> replies=new ArrayList<>();
        void evaluateJavascript(String js,java.util.function.Consumer<String> listener){
            if(failEval)throw new IllegalStateException();
            assert js.endsWith("()") && js.indexOf(';')<0;
            replies.add(listener);
        }
        void postVisualStateCallback(long id,VisualStateCallback callback){
            if(fail)throw new IllegalStateException();
            pending.add(callback);
        }
        void complete(){pending.get(pending.size()-1).onComplete(1L);}
        void setImportantForAccessibility(int flag){}
        void requestFocus(){}
    }
    WebView web=new WebView(),stage=new WebView(),artPending,artDrawn;
    boolean running=true,paired=true,stageReady=true,ready=true,profileApplied=true,rendererLost,
            libraryDrawn,dispatching,homeChooserOpen,stageUnavailable,destroyed,finishing;
    String scene="title";
    Object desk,rescue;
    Probe primary=this,pad=this,startup=this,uiThread=this,shell=this;
    DisplayHealth displayHealth=new DisplayHealth();
    LaunchGate entrance=new LaunchGate();
    int shown,closed,failed,released;
    Runnable offerApps=()->{},next;
    void postDelayed(Runnable job,long delay){assert next==null&&delay==(job==frameLimit&&frameOwner!=web?10000L:"qcom".equals(Build.HARDWARE)?30000L:90000L);next=job;}
    void removeCallbacks(Runnable job){if(next==job)next=null;}
    boolean isDestroyed(){return destroyed;}
    boolean isFinishing(){return finishing;}
    void rendererGone(WebView view){assert view==web;failed++;web=null;rendererLost=true;}
    void routeScreens(){assert stage==null&&stageUnavailable;paired=false;finishOpening();}
    void releaseView(WebView view){assert view!=web;released++;}
    void closeRescue(){if(rescue!=null)closed++;rescue=null;}
    void clearPress(){} void removeView(Object view){} void setDescendantFocusability(int flag){}
    void drawn(){shown++;}
    void begin(){showLibraryAfterDraw();web.complete();}
    void done(){assert shown==1&&pad==null&&next==null&&failed==0;}
""" + methods
    before="""
    public static void main(String[] args){
        Probe p=new Probe();p.stageReady=false;p.begin();
        assert p.libraryDrawn&&p.next==null&&p.shown==0;
        p=new Probe();p.rescue=new Object();p.paired=false;p.begin();
        assert p.closed==1&&p.shown==1;
        System.out.println("R130 reproduced missing stage deadline and premature rescue dismissal");
    }
"""
    after="""
    static void profiles(){
        // Missing, null, explicit false, throw, and no replay of late replies.
        for(int mode=0;mode<4;mode++){
            Probe p=new Probe();WebView view=p.web;view.failEval=mode==3;
            p.applyOpeningProfile("profile()");
            if(mode==0)p.next.run();
            if(mode==1)view.replies.get(0).accept(null);
            if(mode==2)view.replies.get(0).accept("false");
            if(mode!=3)view.replies.get(0).accept("true");
            assert p.failed==1&&p.shown==0&&p.pad!=null&&p.pendingProfile==null;
            assert !p.profileApplied&&p.next==null&&view.pending.isEmpty();
            assert p.displayHealth.failures==1&&!p.displayHealth.missedFrame;
        }
        // Native work owns the window until the user leaves it.
        for(int mode=0;mode<4;mode++){
            Probe p=new Probe();p.applyOpeningProfile("profile()");
            if(mode<2)p.rescue=new Object();else p.desk=new Object();
            if(mode%2==0)p.next.run();else p.web.replies.get(0).accept(null);
            assert p.closed==0&&p.failed==0&&p.startupFailed&&p.web!=null;
            p.rescue=null;p.desk=null;p.finishOpening();
            assert p.failed==1&&p.shown==0;
        }
        Probe p=new Probe();WebView view=p.web;
        p.applyOpeningProfile("first()");Runnable old=p.next;
        p.applyOpeningProfile("replacement()");old.run();view.replies.get(0).accept("true");
        assert !p.profileApplied&&view.pending.isEmpty()&&p.failed==0;
        p.running=false;old=p.next;old.run();assert p.failed==0;
        p.running=true;p.pendingProfile.arm();old.run();
        assert p.failed==0&&view.replies.size()==2;
        view.replies.get(1).accept("true");view.replies.get(1).accept(null);
        assert p.profileApplied&&p.pendingProfile==null&&p.failed==0;
        // A new profile invalidates an outstanding frame from the old one.
        p.applyOpeningProfile("third()");view.complete();assert !p.libraryDrawn;
        view.replies.get(2).accept("true");view.complete();p.stage.complete();p.done();
        p=new Probe();p.running=false;p.applyOpeningProfile("paused()");
        assert p.next==null;p.web.replies.get(0).accept("true");
        assert p.profileApplied&&p.web.pending.isEmpty();
        p.running=true;p.begin();p.stage.complete();p.done();
        p=new Probe();p.running=false;p.applyOpeningProfile("paused()");
        p.web.replies.get(0).accept(null);assert p.failed==0;
        p.running=true;p.finishOpening();assert p.failed==1;
        p=new Probe();p.applyOpeningProfile("closing()");old=p.next;
        p.cancelProfile();p.destroyed=true;old.run();p.web.replies.get(0).accept("true");
        assert p.failed==0&&p.shown==0&&p.next==null;
        System.out.println("PASS missing, invalid, throwing and late profile replies, replacement, pause, resume, no replay, native ownership and destruction");
    }
    public static void main(String[] args){
        profiles();
        for(String device:new String[]{"ranchu","goldfish"}){
            Build.HARDWARE=device;
            Probe slow=new Probe();
            slow.applyOpeningProfile("profile()");
            slow.web.replies.get(0).accept("true");
            assert slow.shown==0 && slow.next!=null;
            slow.next.run();
            assert slow.failed==1 && slow.shown==0 && slow.displayHealth.missedFrame;
            slow=new Probe();slow.begin();slow.stage.complete();slow.done();
        }
        Build.HARDWARE="qcom";
        // Normal, duplicate and stale completions.
        Probe p=new Probe();p.begin();Runnable old=p.next;
        for(int n=0;n<12;n++)p.finishOpening();
        assert p.stage.pending.size()==1&&p.next==old;
        p.stage.complete();old.run();p.web.complete();p.stage.complete();p.done();
        // Missing page, scene, callback or immediate stage provider failure.
        for(int i=0;i<4;i++){
            p=new Probe();WebView art=p.stage,main=p.web;
            if(i==0)p.stageReady=false;
            if(i==1)p.scene=null;
            if(i==3)art.fail=true;
            p.begin();if(i!=3)p.next.run();
            assert p.displayHealth.artworkDropped;
            assert p.web==main&&!p.paired&&p.released==1&&p.shown==0&&p.pad!=null;
            if(i==2)art.complete();
            main.pending.get(0).onComplete(1L);
            assert p.shown==0&&main.pending.size()==2;
            main.complete();p.done();
        }
        // Profile not yet applied must never time out. A broken frame after
        // that point goes to native recovery once and does not claim success.
        for(boolean throwing:new boolean[]{false,true}){
            p=new Probe();p.profileApplied=false;p.showLibraryAfterDraw();assert p.next==null;
            p.profileApplied=true;WebView main=p.web;main.fail=throwing;p.showLibraryAfterDraw();
            if(!throwing){old=p.next;old.run();old.run();main.complete();}
            assert p.failed==1&&p.shown==0&&p.pad!=null&&p.displayHealth.failures==1&&p.displayHealth.missedFrame;
        }
        // Native shelf, controls, activity departure, chooser defer handoff.
        for(int i=0;i<4;i++){
            p=new Probe();p.entrance.reveal();p.begin();
            if(i==0)p.rescue=new Object();
            if(i==1)p.desk=new Object();
            if(i==2)assert p.entrance.routed();
            if(i==3)p.homeChooserOpen=true;
            p.stage.complete();assert p.shown==0&&p.pad!=null&&p.closed==0;
            p.rescue=null;p.desk=null;p.entrance.returned();p.homeChooserOpen=false;
            p.finishOpening();p.done();
        }
        // A callback from a prior resume must not complete a new request
        // even when both requests have the same WebView and callback ID.
        p=new Probe();p.showLibraryAfterDraw();old=p.next;p.running=false;
        old.run();p.web.complete();assert !p.libraryDrawn&&p.failed==0;
        p.clearFrameLimit();p.running=true;p.showLibraryAfterDraw();old.run();
        p.web.pending.get(0).onComplete(1);assert !p.libraryDrawn&&p.failed==0;
        p.web.complete();p.stage.complete();p.done();
        for(int i=0;i<4;i++){
            p=new Probe();p.begin();old=p.next;
            if(i==0)p.running=false;if(i==1)p.destroyed=true;
            if(i==2)p.finishing=true;if(i==3)p.rendererLost=true;
            old.run();p.stage.complete();assert p.shown==0&&p.released==0;
        }
        System.out.println("PASS first-frame fallback, stale tickets, main recovery, native handoff ownership and lifecycle guards");
    }
"""
    with TemporaryDirectory() as scratch:
        test=Path(scratch)/'Probe.java'
        test.write_text(harness+(before if baseline else after)+'}\n'+gate)
        run(['java','-ea',test],check=True)
if len(sys.argv)>1:verify(Path(sys.argv[1]),True)
verify(Path(__file__).resolve().parents[1],False)

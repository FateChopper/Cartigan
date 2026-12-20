"""Run from the repository root with JDK 17 and ANDROID_HOME set. No device commands."""
from pathlib import Path
from tempfile import TemporaryDirectory
import os, shutil, subprocess
here=Path(__file__).resolve().parent
source=(here.parent/'app/src/main/java/dev/thor/home/MainActivity.java').read_text()
def cut(a,b):
    return source[source.index(a):source.index(b,source.index(a))]
test='''
class RecoveryMock {
    static class FrameLayout {
        int removed;
        void removeView(WebView v){removed++;v.parent=null;}
    }
    static class WebView {
        FrameLayout parent=new FrameLayout();
        int destroys,pauses;
        Object getParent(){return parent;}
        void destroy(){assert parent==null; assert destroys++==0;}
        void onPause(){assert destroys==0;pauses++;}
    }
    static void attach(WebView v,FrameLayout parent){
        assert parent==null;
        if(v.getParent()!=null)v.parent.removeView(v);
    }
    WebView artDrawn,artPending;
    RecoveryMock hardware=this,uiThread=this;
    Runnable posted,handoffTimeout=()->{};
    void removeCallbacks(Runnable r){if(posted==r)posted=null;}
    void post(Runnable r){assert posted==null;posted=r;}
    void flush(){if(posted!=null){Runnable r=posted;posted=null;r.run();}}
    boolean finishing,destroyed,running=true,homeChooserOpen,stageReady=true,ready=true,
        quickOpen=true,paired=true,pendingHome=true,dispatching;
    boolean isFinishing(){return finishing;}
    boolean isDestroyed(){return destroyed;}
    String scene="insertion";
    long gameHandoff=1234;
    int sequence,retries,fallbacks,reroutes,focusLoss,countsStopped;
    void focusLost(){focusLoss++;}
    void syncCount(){assert !quickOpen;countsStopped++;}
    void routeScreens(){assert web!=null&&stageUnavailable&&stage==null;reroutes++;}
    void showRecovery(){assert rendererLost;recoveryView=new FrameLayout();fallbacks++;}
    void recreate(){retries++;}
''' + cut('private WebView web, stage;', 'private FrameLayout primary') + cut('private void rendererGone(', 'private void showRecovery(') + '''
    RecoveryMock(){stage=new WebView();web=new WebView();}
    void check(boolean stageFirst,boolean paused,boolean between){
        running=!paused;
        WebView main=web, art=stage;
        rendererGone(stageFirst?art:main);
        if(between)flush();
        rendererGone(stageFirst?main:art);
        rendererGone(main);rendererGone(art);
        flush();
        assert web==null&&stage==null&&main.destroys==1&&art.destroys==1;
        assert !stageReady&&!paired&&!ready&&!dispatching&&!quickOpen&&!pendingHome;
        assert countsStopped==1 && focusLoss==1 && gameHandoff==0;
        assert retries==0 && fallbacks==(paused?0:1);
        if(paused){retryLauncher();assert retries==0;running=true;recoverDisplay();}
        assert fallbacks==1 && retries==0;
        for(int i=0;i<10;i++)recoverDisplay();
        assert retries==0 && fallbacks==1;
        homeChooserOpen=true;retryLauncher();assert retries==0;
        homeChooserOpen=false;retryLauncher();retryLauncher();assert retries==1;
    }
    public static void main(String[] args){
        for(int i=0;i<8;i++)new RecoveryMock().check((i&1)>0,(i&2)>0,(i&4)>0);
        RecoveryMock c=new RecoveryMock();
        c.rendererGone(c.stage);c.flush();
        assert c.reroutes==1 && c.fallbacks==0 && c.web.destroys==0 && !c.rendererLost;
        c=new RecoveryMock(); c.dispatching=true;
        c.rendererGone(c.web);c.flush();
        assert c.stage.pauses==1 && c.stage.destroys==0 && c.stage.parent==null && !c.dispatching;
        assert c.fallbacks==1 && c.retries==0;
        c=new RecoveryMock();c.rendererGone(c.web);c.finishing=true;c.flush();c.retryLauncher();
        assert c.fallbacks==0 && c.retries==0;
        c=new RecoveryMock();c.rendererGone(c.web);c.destroyed=true;c.flush();c.retryLauncher();
        assert c.fallbacks==0 && c.retries==0;
        System.out.println("PASS renderer order, duplicate delivery, shared/individual failure, pause, retry, finishing and destruction");
    }
}
'''
assert 'if(isDestroyed()||rendererLost)return;' in cut('private final class Bridge','private final Handler uiThread')
assert 'if(isDestroyed()||rendererLost)return;' in cut('private void emit(', 'private void apps()')
assert 'rendererGone(view);' in cut('boolean onRenderProcessGone(', 'public void onPageFinished(')
assert source.count('recreate();')==1 and source.count('setWebViewClient(localClient())')==2
assert 'uiThread.removeCallbacks(afterLoss);' in cut('protected void onDestroy()', 'super.onDestroy();')
base=here.parent
with TemporaryDirectory(dir=here) as temp:
    work=Path(temp)
    os.environ['TMPDIR']=str(work)
    shutil.copytree(base/'app/src/main/java',work/'app/src/main/java')
    for name in ['home_role','home_intent','quick_route','tv_host','key_timeout','key_probe','quick_panel']:
        (work/'tests').mkdir(exist_ok=True)
        shutil.copyfile(base/'tests'/f'{name}.py',work/'tests'/f'{name}.py')
    def run(*args):subprocess.run(args,cwd=work,check=True)
    assert (work/'app/src/main/java/dev/thor/home/MainActivity.java').read_text()==source
    shutil.copyfile(base/'app/src/main/AndroidManifest.xml',work/'app/src/main/AndroidManifest.xml')
    run('javac','--release','17','-cp',Path(os.environ['ANDROID_HOME'])/'platforms/android-35/android.jar','-d','classes',*work.glob('app/src/main/java/**/*.java'))
    (work/'RecoveryMock.java').write_text(test)
    run('java','-ea','RecoveryMock.java')
    for t in sorted((work/'tests').glob('*.py')):run('python',t)

"""Lifecycle races around the exact Android startup guard. JDK 17, no Android runtime."""
from pathlib import Path
import subprocess, tempfile
src = (Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home/MainActivity.java').read_text()
def extract(begin, end):
    i=src.index(begin)
    return src[i:src.index(end,i)]
assert 'startup.drawn()' in extract('private void finishOpening()', 'private void openPocket')
assert 'startup.failed()' in extract('private void showRecovery()', 'private boolean recoveryKey(')
assert 'if(rendererLost)recoverDisplay();' in src
assert 'if(interrupted)pad.notice' in src
assert 'if(!entrance.finish())return;' in src
assert "captureRetry();" in extract("super.onCreate(bundle);", "shell=new FrameLayout")
frag=extract('private long startupBuild()', '    private void startWeb()').replace(
    'android.content.pm.PackageManager.NameNotFoundException','MissingPackage')
code="""
import java.util.ArrayDeque;
class Harness extends Parent {
 boolean running=true,startedWeb,rendererLost,retryRequested,done,finishing,layout,denied,allow=true;
 Object last;
 int reads,recoveries,webs,nativeOpens,prepares;
 boolean preferNative;
 void showNativeHome(){
    assert nativeStartup&&!startedWeb&&!rendererLost&&!interrupted;
    if(running)nativeOpens++;
 }
 static final int MODE_PRIVATE=0;
 Queue worker=new Queue(),uiThread=new Queue();
 Harness shell=this;
 boolean isLaidOut(){return layout;}
 boolean isDestroyed(){return done;}
 boolean isFinishing(){return finishing;}
 Object getLastNonConfigurationInstance(){return last;}
 int lookupError;
 class MissingPackage extends Exception {}
 Harness getPackageManager(){assert worker.executing;return this;}
 String getPackageName(){return "test";}
 Harness getPackageInfo(String name,int flags) throws MissingPackage {
     assert name.equals("test")&&flags==0;
     if(lookupError==1)throw new MissingPackage();
     if(lookupError==2)throw new SecurityException();
     return this;
 }
 long getLongVersionCode(){return 121;}
 Object getSharedPreferences(String name,int mode){
    reads++; assert worker.executing && name.equals("cartigan.startup");
    if(denied) throw new IllegalStateException(); return null;
 }
 class Queue {
    boolean executing;
    ArrayDeque<Runnable> items=new ArrayDeque<>();
    void post(Runnable event){items.add(event);}
    void execute(Runnable r){post(r);}
    void removeCallbacks(Runnable e){items.removeIf(k->k==e);}
    void postDelayed(Runnable e,int ms){assert ms==100;post(e);}
    void step(){assert !executing;executing=true;items.remove().run();executing=false;}
 }
 class StartupRecord {
    StartupRecord(Object o,long build){
        assert worker.executing && build==(lookupError==0?121:0);
    }
    boolean nativeHome(){assert worker.executing;return preferNative;}
    boolean prepare(boolean retry){prepares++;assert worker.executing;return allow || retry;}
 }
 void startWeb(){if(startedWeb||!running||isDestroyed()||isFinishing())return;
   assert layout&&!rendererLost&&reads==1;startedWeb=true;webs++;}
 void recoverDisplay(){assert running&&rendererLost;recoveries++;}
""" +frag+ """
 void simulate(int variant){
   preferNative=(variant&128)!=0;
   allow=(variant&1)!=0;
   denied=(variant&2)!=0;
   retryRequested=(variant&4)!=0;
   last=onRetainNonConfigurationInstance();retryRequested=false;
   captureRetry();last=null; // The framework drops this reference before first draw.
   boolean background=(variant&8)!=0;
   beginWeb.run();beginWeb.run();
   assert reads==0&&worker.items.isEmpty()&&uiThread.items.size()==1;
   layout=true;uiThread.step();beginWeb.run();beginWeb.run();
   assert worker.items.size()==1;
   if((variant&16)!=0)running=false;
   worker.step();beginWeb.run();assert worker.items.isEmpty();
   done=(variant&32)!=0;finishing=(variant&64)!=0;running=!background;
   uiThread.step();
   if(done||finishing){assert recoveries==0&&webs==0;return;}
   if(background){
      assert recoveries==0&&webs==0;
      running=true;
      if(rendererLost)recoverDisplay();else beginWeb.run();
   }
   for(int i=0;i<12;i++)beginWeb.run();
   if(preferNative && !denied && (variant&4)==0){
      assert nativeStartup && nativeOpens>0 && prepares==0 && !interrupted;
      assert reads==1 && webCount()==0 && recoveries==0;
      return;
   }
   assert nativeOpens==0 && prepares==(denied?0:1);
   boolean blocked=!allow&&!denied&&(variant&4)==0;
   assert worker.items.isEmpty()&&reads==1&&interrupted==blocked;
   assert webCount()==(blocked?0:1)&&recoveries==(blocked?1:0);
 }
 int webCount(){return webs;}
 public static void main(String[] a){
   for(int error=0;error<3;error++)for(int n=0;n<256;n++){
       Harness activity=new Harness();
       activity.lookupError=error;
       activity.simulate(n);
   }
   System.out.println("PASS 768 launch permutations with Native Home and one-shot full launch, including missing and denied build lookup: late layout, repeated callbacks, background, retry, unavailable preference storage and destroyed activities");
 }
}
class Parent {public Object onRetainNonConfigurationInstance(){return null;}}
"""
with tempfile.TemporaryDirectory() as d:
    p=Path(d)/'Harness.java'
    p.write_text(code)
    subprocess.run(['java','-ea',str(p)],check=True)

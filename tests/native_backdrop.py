"""Test the production native clock with a controllable window and power source."""
from pathlib import Path
import subprocess,tempfile
src=Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
s=(src/'NativeBackdrop.java').read_text()
host=(src/'LaunchPanel.java').read_text()
assert 'backdrop.focus(focus && nativeStartup)' in host and 'backdrop.focus(false)' in host
assert host.count('backdrop.enable()')==1 and 'nativeStartup=true;' in host
visibility=host[host.index('    @Override public void onVisibilityAggregated'):host.index('    @Override protected void onDetachedFromWindow')]
java="""import java.util.*;
class Test {
    static class SystemClock {
        static long t=10;
        static long uptimeMillis(){return t;}
    }
    static class ValueAnimator {
        static boolean active=true;
        static boolean areAnimatorsEnabled(){return active;}
    }
    static class PowerManager {
        boolean saving;
        boolean isPowerSaveMode(){return saving;}
    }
    static class SharedPreferences {
        Map<String,Integer> ints=new HashMap<>();int writes;
        int getInt(String k,int d){return ints.getOrDefault(k,d);}
        SharedPreferences edit(){return this;}
        SharedPreferences putInt(String k,int d){ints.put(k,d);return this;}
        void apply(){writes++;}
    }
    static class Context {
        static final int MODE_PRIVATE=0;
        PowerManager power=new PowerManager();
        SharedPreferences prefs=new SharedPreferences();
        PowerManager getSystemService(Class<?> c){return power;}
        SharedPreferences getSharedPreferences(String k,int mode){
            assert k.equals("cartigan.startup") && mode==0;return prefs;
        }
    }
    static class View {
        Context context=new Context();
        boolean shown=true,focus=true,attached=true;
        Runnable pending;int delay;
        boolean hasWindowFocus(){return focus;}
        boolean isAttachedToWindow(){return attached;}
        boolean isShown(){return shown;}
        public void onVisibilityAggregated(boolean visible){shown=visible;}
        void postOnAnimation(Runnable r){postDelayed(r,8);}
        void post(Runnable r){postDelayed(r,0);}
        void postDelayed(Runnable r,int ms){assert pending==null;pending=r;delay=ms;}
        void removeCallbacks(Runnable r){if(pending==r)pending=null;}
        Context getContext(){return context;}
        void tick(){SystemClock.t+=delay;Runnable r=pending;pending=null;r.run();}
    }
    static class Host extends View {
        boolean nativeStartup;
        NativeBackdrop backdrop;
""" + visibility + """
    }
    static class PocketStyle {
        static class Pearl {
            int count,frames;
            double angle;
            void density(int i){count=i;}
            void phase(double a){angle=a;frames++;assert a>=0 && a<2*Math.PI;}
        }
    }
"""+"    static "+s[s.index('final class NativeBackdrop'):]+"""
    public static void main(String[] args){
        int n=0;
        for(int rate=0;rate<=3;rate++)for(int density=0;density<=2;density++){
            Host v=new Host();
            PocketStyle.Pearl p=new PocketStyle.Pearl();
            NativeBackdrop b=new NativeBackdrop(v,p);
            String[] names={"None","Half","All"};
            String pace=rate==1?"Slow":rate==3?"Lively":"Normal";
            NativeBackdrop.remember(v.context,rate!=0,pace,names[density]);
            NativeBackdrop.remember(v.context,rate!=0,pace,names[density]);
            assert v.context.prefs.writes<=1;
            b.focus(true);
            assert v.pending==null;
            b.enable();assert p.count==density;
            if(rate==0){assert v.pending==null;continue;}
            b.focus(true);b.focus(true);
            for(int i=0;i<510;i++){
                v.tick();
                assert Math.abs(p.angle-(8L*i*rate%24000)*Math.PI/12000)<1e-9;
                n++;
            }
            b.focus(false);
            assert v.pending==null;
            double angle=p.angle;
            SystemClock.t+=20000;
            b.focus(true);v.tick();
            assert angle==p.angle;
            ValueAnimator.active=false;v.tick();
            assert v.delay==1500&&angle==p.angle;
            ValueAnimator.active=true;v.context.power.saving=true;v.tick();
            assert v.delay==1500&&angle==p.angle;
            v.context.power.saving=false;v.tick();
            assert v.delay==8 && angle==p.angle;
            v.backdrop=b;
            v.nativeStartup=true;
            v.onVisibilityAggregated(false);
            assert v.pending==null;
            SystemClock.t+=5000;
            v.onVisibilityAggregated(true);v.onVisibilityAggregated(true);
            v.tick();v.tick();
            assert p.angle!=angle;
            v.focus=false;v.onVisibilityAggregated(true);assert v.pending==null;
            v.focus=true;b.focus(true);
            v.shown=false;v.tick();assert v.pending==null;
            v.attached=false;b.focus(true);assert v.pending==null;
        }
        System.out.println("PASS "+n+" native wallpaper steps, icon densities, saved speeds, focus, detach, battery saver and motion off");
    }
}
"""
with tempfile.TemporaryDirectory() as d:
    path=Path(d)/'Test.java'
    path.write_text(java)
    subprocess.run(['java','-ea',path],check=True)


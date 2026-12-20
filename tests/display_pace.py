"""Exercise the shipped window and view rate policy on a host JVM, without changing a device."""
from pathlib import Path
from subprocess import run
from tempfile import TemporaryDirectory


source = Path(__file__).resolve().parents[1] / 'app/src/main/java/dev/thor/home/DisplayPace.java'
policy = source.read_text()
fixture = '''
import java.util.*;

class Check {
    public static void main(String[] args) {
        Display upper = new Display(1920,1080,60,90,120);
        Display lower = new Display(1240,1080,60);
        Display fastLower = new Display(1240,1080,60,120);
        Display mid = new Display(1280,720,60,90);
        assert DisplayPace.target(upper)==120 && DisplayPace.target(lower)==60;
        assert DisplayPace.target(fastLower)==120 && DisplayPace.target(mid)==90;
        assert DisplayPace.target(new Display(2560,1440,144,120,60))==120;
        assert DisplayPace.target(new Display(2560,1440,144))==0;
        assert DisplayPace.target(new Display(2560,1440,144,119.88f))==119.88f;
        // The TV's 120 Hz option requires a resolution change. Keep the 4K mode.
        Display tv = new Display(3840,2160,60);
        tv.modes.add(new Display.Mode(1920,1080,120));
        assert DisplayPace.target(tv)==60;
        assert DisplayPace.describe("Main",upper).contains("60.0 Hz  ·  supported target 120.0 Hz");

        Context context = new Context();
        Window window = new Window(context,upper);
        DisplayPace.prefer(window);
        DisplayPace.prefer(window);
        assert window.rate()==120 && window.writes==1;
        DisplayPace.prefer(window,lower);
        assert window.rate()==60 && window.writes==2;

        View grid = new View(context), art = new View(context);
        DisplayPace.bind(grid);
        DisplayPace.bind(grid);
        assert grid.listeners.size()==1 && grid.writes==0;
        grid.attach(lower);
        art.attach(upper);
        DisplayPace.bind(art);
        assert grid.rate==60 && art.rate==120;
        grid.detach();
        DisplayPace.refresh(grid);
        assert Float.isNaN(grid.rate) && grid.writes==2;
        art.detach();
        grid.attach(upper);
        art.attach(lower);
        assert grid.rate==120 && art.rate==60;
        DisplayPace.refresh(grid);
        DisplayPace.bind(grid);
        assert grid.writes==3 && grid.listeners.size()==1;
        art.display=fastLower;
        DisplayPace.refresh(art);
        assert art.rate==120;

        context.power.saver=true;
        for(int i=0;i<3;i++){
            DisplayPace.prefer(window,fastLower);
            DisplayPace.refresh(grid);
        }
        assert window.rate()==0 && window.writes==3;
        assert Float.isNaN(grid.rate) && grid.writes==4;
        context.power.saver=false;
        DisplayPace.prefer(window,fastLower);
        DisplayPace.refresh(grid);
        assert window.rate()==120 && grid.rate==120;

        for(int failure=0;failure<4;failure++){
            Display disappearing = new Display(1920,1080,60,120);
            grid.display=disappearing;
            if(failure==0)disappearing.valid=false;
            if(failure==1)disappearing.on=false;
            if(failure==2)disappearing.lost=true;
            if(failure==3)grid.display=null;
            DisplayPace.prefer(window,grid.display);
            DisplayPace.refresh(grid);
            assert window.rate()==0 && Float.isNaN(grid.rate);
            grid.display=mid;
            DisplayPace.prefer(window,mid);
            DisplayPace.refresh(grid);
            assert window.rate()==90 && grid.rate==90;
        }
        grid.detach();
        DisplayPace.bind(null);
        DisplayPace.refresh(null);
        DisplayPace.prefer(null);
        DisplayPace.prefer(null,upper);
        for(int sdk=29;sdk<35;sdk++){
            Build.VERSION.SDK_INT=sdk;
            View old = new View(context);
            old.attach(upper);
            DisplayPace.bind(old);
            DisplayPace.refresh(old);
            DisplayPace.prefer(window);
            assert old.listeners.isEmpty() && old.writes==0 && window.rate()==120;
        }
        System.out.println("PASS 60/90/120/144 Hz, stock and faster lower panel, resolution, swaps, power saver, loss and API 29-35");
    }
}
class Build { static class VERSION {static int SDK_INT=35;} }
class PowerManager {boolean saver; boolean isPowerSaveMode(){return saver;}}
class Context {
    PowerManager power=new PowerManager();
    <T> T getSystemService(Class<T> type){return type.cast(power);}
}
class Display {
    static final int STATE_ON=2;
    boolean valid=true,on=true,lost;
    record Mode(int getPhysicalWidth,int getPhysicalHeight,float getRefreshRate) {}
    List<Mode> modes=new ArrayList<>();
    Display(int w,int h,float... rates){for(float rate:rates)modes.add(new Mode(w,h,rate));}
    Mode getMode(){return modes.get(0);}
    float getRefreshRate(){return getMode().getRefreshRate();}
    int getState(){return on?STATE_ON:1;}
    boolean isValid(){return valid;}
    Mode[] getSupportedModes(){
        if(lost)throw new IllegalStateException("disconnected during query");
        return modes.toArray(Mode[]::new);
    }
}
record WindowManager(Display getDefaultDisplay) {
    static class LayoutParams {float preferredRefreshRate;}
}
class Window {
    Context context;
    WindowManager manager;
    int writes;
    WindowManager.LayoutParams attrs=new WindowManager.LayoutParams();
    Window(Context c,Display d){context=c;manager=new WindowManager(d);}
    Context getContext(){return context;}
    WindowManager getWindowManager(){return manager;}
    WindowManager.LayoutParams getAttributes(){return attrs;}
    void setAttributes(WindowManager.LayoutParams a){assert a==attrs;writes++;}
    float rate(){return attrs.preferredRefreshRate;}
}
class View {
    static final float REQUESTED_FRAME_RATE_CATEGORY_DEFAULT=Float.NaN;
    interface OnAttachStateChangeListener {
        void onViewAttachedToWindow(View view);
        void onViewDetachedFromWindow(View view);
    }
    List<OnAttachStateChangeListener> listeners=new ArrayList<>();
    Context context;
    Display display;
    boolean attached;
    float rate=Float.NaN;
    int writes;
    View(Context c){context=c;}
    Context getContext(){return context;}
    Display getDisplay(){assert attached;return display;}
    boolean isAttachedToWindow(){return attached;}
    void addOnAttachStateChangeListener(OnAttachStateChangeListener l){listeners.add(l);}
    void removeOnAttachStateChangeListener(OnAttachStateChangeListener l){listeners.remove(l);}
    void attach(Display d){display=d;attached=true;listeners.forEach(l->l.onViewAttachedToWindow(this));}
    void detach(){listeners.forEach(l->l.onViewDetachedFromWindow(this));attached=false;display=null;}
    float getRequestedFrameRate(){assert Build.VERSION.SDK_INT>=35;return rate;}
    void setRequestedFrameRate(float value){
        assert Build.VERSION.SDK_INT>=35 && (value>0 || Float.isNaN(value));
        writes++;
        rate=value;
    }
}
'''
with TemporaryDirectory() as folder:
    test = Path(folder) / 'Check.java'
    test.write_text(fixture + policy[policy.index('final class DisplayPace'):])
    run(['java', '-ea', str(test)], check=True)

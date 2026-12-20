"""Exercise Hardware.update() with a fake display manager and real routing decisions."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess

src = (Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home/Hardware.java').read_text()
host=(Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home/MainActivity.java').read_text()
route='emit("dock",Boolean.toString(docked||hardware.externalDisplay));'
assert route in host[host.index('hardware=new Hardware('):host.index('storage=new Storage(')]
assert route in host[host.index('case "ready":'):host.index('case "save":')]
update = src[src.index('private void update()'):src.index('private static boolean same(')]
# Exercise actual startup, resume and recovery routing with the same displays.
def between(text, start, end):
    i = text.index(start)
    return text[i:text.index(end, i)]
initial = between(src, 'private String mode = ', ';') + ';'
switch = between(src, 'void mode(String value)', 'void card(')
restore = between(host, 'private void restoreDisplayMode()', 'void mediaClosed()')
entry = between(host, 'private void presentActions(boolean lost){', 'if(pad==null){')
assert 'presentActions(true);' in between(host,'private void showNativeHome()', 'private void presentActions(')
assert 'presentActions(true);' in between(host,'private void showRecovery()', 'private boolean recoveryKey(')
assert 'restoreDisplayMode();' in between(host, 'configureWeb();', 'routeScreens();')
assert 'restoreDisplayMode();' in between(host, 'void mediaClosed()', 'private boolean homeChooserOpen;')
assert 'restoreDisplayMode();' in between(host, 'super.onResume();', 'deliverHome();')
java = """
import java.util.function.Consumer;
class TvHost {
    record Display(int getDisplayId, int getFlags, int getState, Mode getMode) {
        record Mode(int getPhysicalWidth, int getPhysicalHeight){}
        static final int FLAG_PRIVATE=4, FLAG_PRESENTATION=8, DEFAULT_DISPLAY=0, STATE_OFF=1;
        boolean isValid(){return true;}
    }
    Display upper=new Display(0,8,2,new Display.Mode(1920,1080)),
            lower=new Display(4,8,2,new Display.Mode(1080,1240)),
            big=new Display(8,8,2,new Display.Mode(3840,2160)),
            spare=new Display(9,8,2,new Display.Mode(1920,1080)),
            current=upper, companion,tv;
    TvHost host=this,displays=this;
    Display[] screens={upper,lower};
    Display[] getDisplays(){return screens;}
    TvHost getWindowManager(){return this;}
    Display getDefaultDisplay(){return current;}
    boolean isFinishing(){return false;}
    boolean active=true,closed,panelEnabled=true,hidden;
    boolean nativeStartup,rendererLost;
    Object web;
    String display="auto";
    void endGame(){}
""" + initial + switch + restore + entry + "}\n" + """
    void startup(){
        screens=new Display[]{upper,lower,big};
        display="tv";
        update();
        assert companion==null && tv==null && lastDock;
        for(int cycle=0;cycle<8;cycle++){
            nativeStartup=true;
            presentActions(true);
            restoreDisplayMode();
            update();
            assert companion==null && tv==null && display.equals("tv");
            nativeStartup=false;
            web=new Object();
            restoreDisplayMode();
            assert companion==lower && tv==big;
            presentActions(false);
            assert companion==lower && tv==big;
            web=null;
            rendererLost=true;
            presentActions(true);
            assert companion==null && tv==null;
            for(int resume=0;resume<4;resume++){
                update();restoreDisplayMode();
                assert companion==null && tv==null && display.equals("tv");
            }
            rendererLost=false;
        }
        screens=new Display[]{upper,lower};
        display="auto";web=new Object();
        restoreDisplayMode();assert companion==lower && tv==null;
    }
    Boolean lastDock; boolean externalDisplay;
    int changes;
    boolean shield;
    TvHost hardware=this;
    void emit(String name,String value){assert name.equals("dock");shield=Boolean.parseBoolean(value);}
    Consumer<Boolean> docked=state->{changes++;boolean docked=state;""" + route + """};
    boolean same(Display a,Display b){return a==b;}
    void releasePanel(){companion=null;}
    void openPanel(Display d){assert d!=current;companion=d;}
    void stopMirror(){tv=null;}
    void openMirror(Display d){assert d!=current;tv=d;}
""" + update + """
    void check(){
        mode="auto";
        update();assert !lastDock && companion==lower && tv==null;
        screens=new Display[]{upper,lower,big};
        update();assert lastDock && tv==null;
        current=big;update();assert lastDock && changes==2 && tv==null;
        mode="handheld";update();assert !lastDock && externalDisplay && shield;
        screens=new Display[]{upper,lower};current=upper;
        int old=changes;update();assert !lastDock && !externalDisplay && !shield && changes==old+1;
        screens=new Display[]{upper,lower,big};current=big;
        update();assert !lastDock && externalDisplay && shield && changes==old+2;
        mode="tv";screens=new Display[]{upper,big,lower,spare};
        update();assert lastDock && tv==null;
        current=upper;screens=new Display[]{upper,big,lower};
        update();assert tv==big;
        screens=new Display[]{upper,lower,big,spare};
        update();assert tv==big;
        screens=new Display[]{upper,lower,spare,big};
        update();assert tv==big;
        screens=new Display[]{upper,lower,spare};
        update();assert tv==spare;
        screens=new Display[]{upper,lower,spare,big};
        update();assert tv==spare;
        current=big;update();assert tv==null && lastDock;
        mode="auto";current=lower;screens=new Display[]{upper,lower};
        update();assert !lastDock && companion==null;
        current=upper;
        screens=new Display[]{upper,lower,new Display(8,12,2,big.getMode()),new Display(9,8,1,big.getMode())};
        update();assert !lastDock && companion==lower;
        screens=new Display[]{upper,lower,big};current=big;lastDock=null;
        update();assert lastDock;
        current=upper;screens=new Display[]{upper,lower};
        update();assert !lastDock && companion==lower;
    }
    public static void main(String[] args){new TvHost().check();new TvHost().startup();}
}
"""
with TemporaryDirectory() as tmp:
    f = Path(tmp)/'TvHost.java'
    f.write_text(java)
    subprocess.run(['java','-ea',str(f)],check=True)
print('Native Home, delayed startup, recovery and repeated resumes released or retained the correct display')
print('TV host startup, dock, activity move, overrides, mirror release, private/off exclusions and undock passed')

# Hold a copy request open across a rotation. Exercise the production callback
# rather than assuming that PixelCopy completes before the next layout.
copy = src[src.index('private Bitmap front, back;'):src.index('private final Runnable timeout')]
mock = """
class Mirror {
    static class WindowManager { static class LayoutParams { static final int FLAG_SECURE=1; } }
    static class Bitmap {
        enum Config {ARGB_8888}
        int width,height;
        int getWidth(){return width;}
        int getHeight(){return height;}
        static Bitmap createBitmap(int w,int h,Config c){
            Bitmap b=new Bitmap();b.width=w;b.height=h;return b;
        }
    }
    static class ImageView {
        Bitmap shown;
        void setImageBitmap(Bitmap b){shown=b;}
        void setImageDrawable(Object d){shown=null;}
    }
    static class Window {
        View view=new View();
        int flags;
        View getDecorView(){return view;}
        Window getAttributes(){return this;}
    }
    static class View {
        int width=1920,height=1080;
        int getWidth(){return width;}
        int getHeight(){return height;}
    }
    static class PixelCopy {
        static final int SUCCESS=0;
        static java.util.function.IntConsumer callback;
        static void request(Window w,Bitmap b,java.util.function.IntConsumer c,Mirror h){callback=c;}
    }
    boolean active=true;
    Mirror tv=this,host=this,main=this;
    ImageView mirror=new ImageView();
    Window window=new Window();
    Window getWindow(){return window;}
    boolean isShowing(){return true;}
    boolean hasWindowFocus(){return true;}
    Runnable next;
    void postDelayed(Runnable r,int ms){next=r;}
""" + copy + """
    void check(){
        copy();PixelCopy.callback.accept(0);
        assert mirror.shown.width==1280 && mirror.shown.height==720;
        next.run();
        window.view.width=1080;window.view.height=1920;
        PixelCopy.callback.accept(0);
        assert mirror.shown==null:"frame with obsolete geometry was displayed";
        next.run();PixelCopy.callback.accept(0);
        assert mirror.shown.width==720 && mirror.shown.height==1280;
        next.run();window.flags=1;PixelCopy.callback.accept(0);assert mirror.shown==null;
        window.flags=0;next.run();mirror=new ImageView();PixelCopy.callback.accept(0);
        assert mirror.shown==null;
    }
    public static void main(String[] args){new Mirror().check();}
}
"""
with TemporaryDirectory() as tmp:
    f = Path(tmp)/'Mirror.java'
    f.write_text(mock)
    subprocess.run(['java','-ea',str(f)],check=True)
print('Stable mirror target, stale frame suppression, portrait resize and secure-window guard passed')

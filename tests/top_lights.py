"""Deterministic Java test of the real sampler and driver logic, no physical LED access."""
from pathlib import Path
import subprocess
import tempfile

java = Path(__file__).resolve().parents[1] / "app/src/main/java/dev/thor/home"
main = (java/"MainActivity.java").read_text()
assert "lights.blur()" in main and "lights.pause()" in main and "lights.resume()" in main
assert 'p.optBoolean("check"),p.optBoolean("single")' in main
def implementation(name):
    code = (java/(name+".java")).read_text()
    return code[code.index("final class "+name):]

sampler = implementation("ScreenPalette")
driver = implementation("StickLights").replace("@android.annotation.TargetApi(31)", "")
assert "MediaProjection" not in sampler and "Runtime.getRuntime" not in driver
# Run driver jobs on the test thread. Handler messages still wait for an explicit tick.
driver = driver.replace("ExecutorService IO=Executors.newSingleThreadExecutor()", "java.util.concurrent.Executor IO=Runnable::run")
doubles = """
import java.util.*;
import java.util.function.*;
import java.util.concurrent.atomic.AtomicReference;
import java.io.IOException;
import java.nio.charset.StandardCharsets;

class SystemClock { static long time; static long uptimeMillis(){return time;} }
class Looper { static Looper getMainLooper(){return null;} }
class Handler {
    Handler(Looper loop){}
    static Runnable scheduled, posted;
    static long delay;
    boolean postDelayed(Runnable job,long ms){
        assert scheduled==null && ms>=0;
        scheduled=job;delay=ms;return true;
    }
    void removeCallbacks(Runnable job){if(job==scheduled)scheduled=null;}
    void post(Runnable job){assert posted==null; posted=job;}
    static void step(){
        Runnable job=scheduled;scheduled=null;assert job!=null;
        SystemClock.time+=delay;job.run();
    }
}
class Display {
    static final int DEFAULT_DISPLAY=0, STATE_ON=2;
    int id=0,state=STATE_ON;
    boolean valid=true;
    int getDisplayId(){return id;} int getState(){return state;} boolean isValid(){return valid;}
}
class View {
    static final int VISIBLE=0;
    Display d=new Display();
    boolean shown=true;
    boolean isShown(){return shown;} int getWindowVisibility(){return 0;}
    Display getDisplay(){return d;}
}
class Window { View root=new View(); View peekDecorView(){return root;} }
class Context { Object getContentResolver(){return null;} }
class Activity extends Context {
    boolean focused=true;
    Window window=new Window();
    Context getApplicationContext(){return this;}
    Window getWindow(){return window;} boolean isFinishing(){return false;}
    boolean isDestroyed(){return false;} boolean hasWindowFocus(){return focused;}
}
class Color {
    static int rgb(int r,int g,int b){return 0xff000000|(r<<16)|(g<<8)|b;}
    static int red(int c){return (c>>16)&255;} static int green(int c){return (c>>8)&255;} static int blue(int c){return c&255;}
    static int parseColor(String value){return 0xff123456;}
}
class Bitmap {
    static class Config {static final int ARGB_8888=1;}
    static Bitmap createBitmap(int w,int h,int f){assert w==32&&h==18;return new Bitmap();}
    static int left=0xffff0000, right=0xff0000ff;
    static int[] bands;
    int getPixel(int x,int y){
        assert y>=2&&y<16;
        return bands==null?(x<16?left:right):bands[x/8];
    }
}
class PixelCopy {
    static final int SUCCESS=0, ERROR_UNKNOWN=1;
    static int requests;
    static boolean denied;
    static IntConsumer callback;
    static void request(Window window,Bitmap tile,IntConsumer done,Handler handler){
        assert window.root.d.id==0 && callback==null;
        requests++;
        if(denied)throw new IllegalArgumentException();
        callback=done;
    }
    static void complete(){
        IntConsumer cb=callback;callback=null;assert cb!=null;cb.accept(SUCCESS);
    }
}
class Build {
    static String MANUFACTURER="AYN",BRAND="AYN",MODEL="Thor",DEVICE="odin2thor",PRODUCT="Thor";
    static class VERSION {static int SDK_INT=33;}
}
class Settings {static class System {static String getString(Object resolver,String name){return null;}}}
class File {
    static int probes;
    static boolean writable;
    File(String path){assert path.matches("/sys/class/sn3112[lr]/led/(enable|brightness)");probes++;}
    boolean canWrite(){return writable;}
}
class FileOutputStream implements AutoCloseable {
    static List<String> writes=new ArrayList<>();
    String path;
    FileOutputStream(String name){assert File.writable;path=name;}
    void write(byte[] data){writes.add(path+"="+new String(data,StandardCharsets.US_ASCII));}
    public void close(){}
}
class InputDevice {
    static final int SOURCE_GAMEPAD=1,SOURCE_JOYSTICK=2;
    static InputDevice pad=new InputDevice();
    LightsManager manager=new LightsManager();
    boolean external,virtual;
    static int[] getDeviceIds(){return new int[]{1};}
    static InputDevice getDevice(int i){return pad;}
    boolean isVirtual(){return virtual;} boolean isExternal(){return external;}
    boolean supportsSource(int s){return true;} LightsManager getLightsManager(){return manager;}
}
record Light(int ordinal){
    static final int LIGHT_TYPE_INPUT=1;
    boolean hasRgbControl(){return true;} int getType(){return 1;} int getOrdinal(){return ordinal;}
}
class LightState {
    static class Builder {
        int color; Builder setColor(int c){color=c;return this;} int build(){return color;}
    }
}
class LightsRequest {
    static class Builder {
        int[] values=new int[2];
        Builder addLight(Light light,int color){values[light.ordinal()]=color;return this;}
        int[] build(){return values;}
    }
}
class LightsManager {
    List<Light> list=List.of(new Light(1),new Light(0));
    List<Light> getLights(){return list;}
    static int opens,closes,writes,left,right;
    static boolean error;
    LightsSession openSession(){opens++;return new LightsSession();}
    static class LightsSession {
        void requestLights(int[] colors){
            if(error)throw new SecurityException();
            writes++;left=colors[0];right=colors[1];
        }
        void close(){closes++;}
    }
}
"""
tests = """
class Test {
    static void frame(){Handler.step();PixelCopy.complete();}
    public static void main(String[] args){
        Activity host=new Activity();List<String> events=new ArrayList<>();
        ScreenPalette lights=new ScreenPalette(host,(name,value)->events.add(name+"="+value));
        lights.resume();assert Handler.scheduled==null;
        lights.mode(true,100,false,true,false,"Accents");
        for(int i=0;i<200;i++)lights.refresh();
        frame();
        assert LightsManager.left==Bitmap.left && LightsManager.right==Bitmap.right;
        assert events.get(1).equals("palette=#ff0000,#0000ff");
        for(int i=0;i<350;i++){
            assert Handler.delay==200;frame();
        }
        assert SystemClock.time==70000 && events.size()==2;
        assert LightsManager.writes==1 && File.probes==0;
        Bitmap.left=0xff00ff00;
        frame();assert LightsManager.left==0xff7f7f00;
        lights.mode(true,100,true,true,true,"Accents");
        Handler.step();assert PixelCopy.callback==null && Handler.delay==600;
        frame();assert LightsManager.left==LightsManager.right && Handler.delay==800;
        assert events.get(2).equals("palette=#007f7f,#007f7f");
        // Turning off with Preview must release hardware before a stale capture completes.
        Handler.step();int writes=LightsManager.writes;
        lights.mode(false,40,false,true,false,"Accents");
        assert LightsManager.closes==1;
        PixelCopy.complete();frame();
        assert events.contains("palette=#006600,#000066");
        assert Handler.scheduled==null && LightsManager.writes==writes;
        // A pause followed by rapid resume discards the old frame, without reusing its tile.
        lights.mode(true,40,false,false,false,"Accents");Handler.step();lights.pause();lights.resume();
        assert Handler.scheduled==null;PixelCopy.complete();
        assert LightsManager.writes==writes;
        frame();assert LightsManager.writes==writes+1;
        Handler.step();host.focused=false;lights.blur();PixelCopy.complete();
        assert Handler.scheduled==null && LightsManager.closes==LightsManager.opens;
        host.focused=true;host.window.root.d.id=1;lights.refresh();
        assert Handler.scheduled==null;
        host.window.root.d.id=0;host.window.root.d.state=1;lights.refresh();
        assert Handler.scheduled==null;
        host.window.root.d.state=2;lights.refresh();Handler.step();
        host.window.root.shown=false;PixelCopy.complete();
        assert Handler.scheduled==null && LightsManager.closes==LightsManager.opens;
        host.window.root.shown=true;lights.refresh();PixelCopy.denied=true;
        Handler.step();Handler.step();Handler.step();lights.refresh();
        assert Handler.scheduled==null && events.get(events.size()-1).contains("unavailable");
        PixelCopy.denied=false;LightsManager.error=true;
        lights.mode(true,20,false,true,false,"Accents");frame();
        Handler.posted.run();Handler.posted=null;
        assert Handler.scheduled==null && events.get(events.size()-1).contains("disconnected");
        assert LightsManager.closes==LightsManager.opens;
        // Preview must work on unsupported devices without probing stock nodes.
        Build.BRAND=Build.MANUFACTURER="Other";File.writable=true;
        lights.mode(true,100,false,true,false,"Accents");frame();
        assert Handler.scheduled==null && File.probes==0;
        Build.MANUFACTURER="AYN";Build.MODEL=Build.PRODUCT=Build.DEVICE="Odin2";
        lights.mode(true,100,false,false,false,"Accents");assert Handler.scheduled==null && File.probes==0;
        Build.DEVICE="odin2thor";File.writable=false;
        InputDevice.pad.external=true;lights.mode(true,100,false,false,false,"Accents");
        assert Handler.scheduled==null;
        InputDevice.pad.external=false;InputDevice.pad.virtual=true;
        lights.mode(true,100,false,false,false,"Accents");assert Handler.scheduled==null;
        InputDevice.pad.virtual=false;
        InputDevice.pad.manager.list=List.of(new Light(0),new Light(0));
        lights.mode(true,100,false,false,false,"Accents");assert Handler.scheduled==null;
        assert FileOutputStream.writes.isEmpty();
        File.writable=true;lights.mode(true,100,false,false,false,"Accents");frame();
        assert FileOutputStream.writes.size()==4;
        assert FileOutputStream.writes.get(1).endsWith("sn3112l/led/brightness=1-0:255:0");
        assert FileOutputStream.writes.get(3).endsWith("sn3112r/led/brightness=1-0:0:255");
        lights.pause();assert FileOutputStream.writes.size()==6 && Handler.scheduled==null;
        Bitmap.bands=new int[]{0xff000000,0xffff0000,0xff00ff00,0xff0000ff};
        lights.resume();
        String[] zones={"Artwork","Edges","Scene","invalid"};
        String[] colors={"#ff0000,#00ff00","#000000,#0000ff","#7f0000,#007f7f","#fe0000,#007f7f"};
        for(int i=0;i<zones.length;i++){
            lights.mode(false,100,false,true,false,zones[i]); frame();
            String last=events.get(events.size()-1);
            assert last.equals("palette="+colors[i]):last;
        }
        assert Handler.scheduled==null && FileOutputStream.writes.size()==6;
        System.out.println("PASS artwork, edges, scene average, fallback and preview without hardware writes");
        System.out.println("PASS upper-only LED sampling, 70s continuous tracking, Eco, shared color, off preview, stale frames, driver and identity guards");
    }
}
"""
with tempfile.TemporaryDirectory() as work:
    Path(work,"Test.java").write_text(doubles+driver+sampler+tests)
    subprocess.run(["javac","--release","17","Test.java"],cwd=work,check=True)
    subprocess.run(["java","-ea","Test"],cwd=work,check=True)

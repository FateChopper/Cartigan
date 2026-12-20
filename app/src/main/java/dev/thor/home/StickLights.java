package dev.thor.home;

import android.app.Activity;
import android.content.Context;
import android.graphics.Color;
import android.hardware.lights.Light;
import android.hardware.lights.LightState;
import android.hardware.lights.LightsManager;
import android.hardware.lights.LightsRequest;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.provider.Settings;
import android.view.InputDevice;
import java.util.Locale;
import java.io.File;
import java.io.IOException;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.concurrent.Executors;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.atomic.AtomicReference;

/** Main-thread lifecycle. Only the latest color pair is queued for the driver. */
final class StickLights {
    private final Context context;
    private static final ExecutorService IO=Executors.newSingleThreadExecutor();
    private final Handler main=new Handler(Looper.getMainLooper());
    private Output current;
    private AtomicReference<Runnable> pending=new AtomicReference<>();

    private final Runnable disconnected;

    StickLights(Activity host, Runnable disconnected) {
        context = host.getApplicationContext();
        this.disconnected = disconnected;
    }

    private static boolean thor() {
        String maker = (Build.MANUFACTURER + " " + Build.BRAND).toLowerCase(Locale.ROOT);
        String product = (Build.MODEL + " " + Build.DEVICE + " " + Build.PRODUCT).toLowerCase(Locale.ROOT);
        boolean ayn = java.util.Arrays.asList(maker.split("[^a-z0-9]+")).contains("ayn");
        return ayn && (product.contains("odin2thor")
                || java.util.Arrays.asList(product.split("[^a-z0-9]+")).contains("thor"));
    }

    private interface Output {
        void apply(int left,int right) throws IOException;
        void release();
    }

    String start(){
        if(current!=null)return "";
        try {
            if (!thor()) return "Preview only · AYN Thor required";
            // Prefer a reversible public Android session. Never address external pads.
            if (Build.VERSION.SDK_INT >= 31) {
                try { current = InputLights.find(); }
                catch (RuntimeException unavailable) { /* Check the existing stock interface below. */ }
            }
            if (current == null && Rings.available()) current = new Rings(context);
            if (current == null) return "Preview only · No accessible Thor lights";
            return "";
        } catch(RuntimeException denied){
            return "The firmware did not grant access to controller lighting.";
        }
    }

    void colors(int left,int right){
        Output target=current;
        if(target==null)return;
        Runnable next=()->{
            try{target.apply(left,right);}
            catch(IOException|RuntimeException unavailable){
                main.post(()->{
                    if(current!=target)return;
                    stop();
                    disconnected.run();
                });
            }
        };
        AtomicReference<Runnable> queue=pending;
        if(queue.getAndSet(next)==null)IO.execute(()->{
            Runnable job=queue.getAndSet(null);
            if(job!=null)job.run();
        });
    }

    void stop(){
        Output target=current;
        current=null;
        pending.set(null);
        pending=new AtomicReference<>();
        if(target!=null)IO.execute(target::release);
    }

    // Thor SN3112 ring protocol and vendor setting names confirmed against AmbiAnalog:
    // github.com/mkaflowski/AmbiAnalog/blob/main/app/src/main/java/pl/mateuszkaflowski/ambiled/led/ThorLeds.kt . Only existing writable nodes.
    private static final class Rings implements Output {
        private static final String[] DIR={"/sys/class/sn3112l/led/","/sys/class/sn3112r/led/"};
        private final Context context;
        private final int[] sent={-1,-1};
        private final boolean[] touched=new boolean[2];

        Rings(Context context){this.context=context;}
        static boolean available(){
            for(String path:DIR)
                if(!new File(path+"enable").canWrite()||!new File(path+"brightness").canWrite())return false;
            return true;
        }
        private static void write(int i,String name,String value) throws IOException {
            try(FileOutputStream out=new FileOutputStream(DIR[i]+name)){
                out.write(value.getBytes(StandardCharsets.US_ASCII));
            }
        }
        private static String rgb(int color,float scale){
            return "1-"+Math.round(Color.red(color)*scale)+":"+Math.round(Color.green(color)*scale)
                    +":"+Math.round(Color.blue(color)*scale);
        }
        @Override public void apply(int left,int right) throws IOException {
            for(int i=0;i<2;i++){
                int color=(i==0?left:right)&0xffffff;
                if(sent[i]==color)continue;
                if(!touched[i]){
                    write(i,"enable","1");
                    touched[i]=true;
                }
                write(i,"brightness",rgb(color,1f));
                sent[i]=color;
            }
        }
        private String read(String key,int i,String fallback){
            try{
                String value=Settings.System.getString(context.getContentResolver(),key);
                if(value!=null)return value.split(",")[i].trim();
            }catch(RuntimeException ignored){}
            return fallback;
        }
        @Override public void release(){
            float level=.5f;
            try{
                float parsed=Float.parseFloat(read("led_light_brightness_percent",0,"0.5"));
                if(parsed>=0&&parsed<=1)level=parsed;
            }catch(NumberFormatException ignored){}
            for(int i=0;i<2;i++){
                if(!touched[i])continue;
                boolean on="1".equals(read("joystick_light_enabled",i,"0"));
                try{
                    if(on){
                        int color=Color.parseColor(read("joystick_led_light_picker_color",i,"#2BE0D8"));
                        write(i,"brightness",rgb(color,level));
                    }
                    write(i,"enable",on?"1":"0");
                }catch(IOException|RuntimeException ignored){
                    try{write(i,"enable","0");}catch(IOException|RuntimeException unavailable){}
                }
            }
        }
    }

    @android.annotation.TargetApi(31)
    private static final class InputLights implements Output {
        private final LightsManager.LightsSession session;
        private final Light first,second;
        private InputLights(LightsManager manager,Light a,Light b){
            first=a;second=b;session=manager.openSession();
        }
        static Output find(){
            for(int id:InputDevice.getDeviceIds()){
                InputDevice pad=InputDevice.getDevice(id);
                if(pad==null||pad.isVirtual()||pad.isExternal()||
                   !(pad.supportsSource(InputDevice.SOURCE_JOYSTICK)||pad.supportsSource(InputDevice.SOURCE_GAMEPAD)))continue;
                LightsManager manager=pad.getLightsManager();
                if(manager==null)continue;
                ArrayList<Light> rgb=new ArrayList<>();
                for(Light item:manager.getLights())
                    if(item.getType()==Light.LIGHT_TYPE_INPUT&&item.hasRgbControl())rgb.add(item);
                if(rgb.size()!=2)continue;
                rgb.sort(Comparator.comparingInt(Light::getOrdinal));
                if (rgb.get(0).getOrdinal() == rgb.get(1).getOrdinal()) continue;
                return new InputLights(manager,rgb.get(0),rgb.get(1));
            }
            return null;
        }
        @Override public void apply(int left,int right){
            session.requestLights(new LightsRequest.Builder()
                .addLight(first,new LightState.Builder().setColor(left|0xff000000).build())
                .addLight(second,new LightState.Builder().setColor(right|0xff000000).build()).build());
        }
        @Override public void release(){
            try{session.close();}catch(RuntimeException ignored){}
        }
    }
}

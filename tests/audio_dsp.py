"""Exercise production routing, lifecycle and Android EQ attachment with JDK doubles."""
from pathlib import Path
from tempfile import TemporaryDirectory
import re
import subprocess

src=Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
dsp=(src/'SessionDsp.java').read_text()
policy=(src/'ToneSessions.java').read_text().split('package dev.thor.home;',1)[1]
host=(src/'MainActivity.java').read_text()
for marker in ('audioDsp.foreground(true)', 'audioDsp.close()', 'case "audioDsp":', 'audioDsp.command(p)'):
    assert marker in host, marker
for marker in ('AudioRecord','getActivePlaybackConfigurations','MediaProjection','Visualizer','getDeviceName',
               'getAddress()', 'setStreamVolume', 'Runtime.getRuntime()', 'new Equalizer(0, 0)'):
    assert marker not in dsp, marker
for marker in ('prefs.getBoolean("enabled", false)','app.unregisterReceiver(sessions)',
               'manager.unregisterAudioDeviceCallback(devices)','thread.quitSafely()', 'Manifest.permission.MODIFY_AUDIO_SETTINGS'):
    assert marker in dsp, marker

def between(a,b):
    start=dsp.index(a)
    return dsp[start:dsp.index(b,start)]

route=between('    private static String kind','    private void refresh()')
receiver=between('    private final BroadcastReceiver sessions','    private void monitor()')
attach=between('    private ToneSessions.Effect attach','    private void report()')
constants=sorted(set(re.findall(r'\bTYPE_[A-Z0-9_]+',route)))
body = '''
import java.util.*;
import java.util.function.BiConsumer;
''' + policy + '''
class Test {
    static class Build {static class VERSION {static int SDK_INT=35;}}
    record AudioDeviceInfo(int getType){}
    static class AudioAttributes {
        static int USAGE_MEDIA=1;
        static class Builder {
            Builder setUsage(int v){return this;}
            AudioAttributes build(){return new AudioAttributes();}
        }
    }
    static class AudioManager {
        static final int GET_DEVICES_OUTPUTS=2;
        List<AudioDeviceInfo> route=List.of();
        List<AudioDeviceInfo> getAudioDevicesForAttributes(AudioAttributes a){return route;}
        AudioDeviceInfo[] getDevices(int mask){return route.toArray(new AudioDeviceInfo[0]);}
    }
    static class PackageManager {
        static class NameNotFoundException extends Exception {}
        int getPackageUid(String owner,int flags)throws NameNotFoundException{
            if(!owner.startsWith("test."))throw new NameNotFoundException();
            return 47;
        }
    }
    static class Context {
        String getPackageName(){return "test.cartigan";}
        PackageManager getPackageManager(){return new PackageManager();}
    }
    record Intent(String getAction,String owner,int id,int kind) {
        int getIntExtra(String tag,int fallback){return tag.equals("id")?id:kind;}
        String getStringExtra(String tag){return owner;}
    }
    static class BroadcastReceiver {
        int uid=47;
        int getSentFromUid(){return uid;}
        public void onReceive(Context ctx, Intent i){}
    }
    static class AudioEffect {
        static final int SUCCESS=0, CONTENT_TYPE_MUSIC=0, CONTENT_TYPE_VOICE=3;
        static final String ACTION_OPEN_AUDIO_EFFECT_CONTROL_SESSION="open",
            ACTION_CLOSE_AUDIO_EFFECT_CONTROL_SESSION="close",
            EXTRA_AUDIO_SESSION="id",EXTRA_PACKAGE_NAME="pkg",EXTRA_CONTENT_TYPE="content";
    }
    static class Equalizer {
        static int made,released;
        static Equalizer latest;
        final int id;
        boolean enabled,done;
        BiConsumer<Equalizer,Boolean> control;
        Equalizer(int priority,int session){
            assert priority==0 && session>0;
            id=session;
            if (id==99)throw new UnsupportedOperationException();
            enabled=id==98;
            made++;
            latest=this;
        }
        void release(){assert !done;done=true;released++;}
        boolean hasControl(){return id!=97;}
        boolean getEnabled(){return enabled;}
        int setEnabled(boolean value){assert id!=98;enabled=value;return id==96?-1:0;}
        int getNumberOfBands(){return 5;}
        short[] getBandLevelRange(){return new short[]{-800,800};}
        int getCenterFreq(short i){return new int[]{60000,230000,910000,3770000,14000000}[i];}
        void setBandLevel(short i,short level){
            assert level>=-800 && level<=0;
            if(id==95)throw new UnsupportedOperationException();
        }
        void setControlStatusListener(BiConsumer<Equalizer,Boolean> c){control=c;}
    }
    static class Worker {void post(Runnable task){task.run();}}
    final Worker worker=new Worker();
    final AudioManager manager=new AudioManager();
    final Context app=new Context();
    final ToneSessions tones=new ToneSessions(this::attach);
    boolean listening=true,closed;
    void report(){}
''' + ''.join(f'    static final int {name}={i};\n' for i,name in enumerate(constants,1))+route+receiver+attach+'''
    void set(int... devices){
        manager.route=Arrays.stream(devices).mapToObj(AudioDeviceInfo::new).toList();
        tones.update(tones.enabled,output(),Map.of());
    }
    void play(String pkg,int session,boolean opened){
        sessions.onReceive(app,new Intent(opened?"open":"close",pkg,session,0));
    }
    void run(){
        String player="test.music";
        set(TYPE_BUILTIN_SPEAKER);
        play(player,12,true);
        assert tones.status(true).equals("off") && Equalizer.made==0;
        tones.update(true,output(),Map.of("wired","speaker","bluetooth","warm","usb","night"));
        assert tones.status(true).equals("waiting") && tones.status(false).equals("unavailable");
        for(String owner:new String[]{"unknown","test.cartigan",null})play(owner,17,true);
        play(player,0,true);
        play(player,-1,true);
        sessions.uid=12;play(player,12,true);sessions.uid=47;
        sessions.onReceive(app,new Intent("open",player,12,3));
        assert Equalizer.made==0;
        play(player,12,true);play(player,12,true);play("test.other",12,false);
        assert tones.status(true).equals("active") && tones.active()==1 && Equalizer.made==1;
        Equalizer first=Equalizer.latest;
        var stale=first.control;
        set(TYPE_BLUETOOTH_A2DP);
        assert first.done && tones.active()==1 && tones.preset().equals("warm");
        stale.accept(first,false);
        assert tones.active()==1;
        set(TYPE_USB_HEADSET);assert tones.preset().equals("night");
        set(TYPE_WIRED_HEADPHONES);
        assert tones.active()==0 && tones.status(true).equals("bypass");
        tones.update(true,output(),Map.of("wired","clarity"));
        assert tones.active()==1 && tones.preset().equals("clarity");
        for(String name:List.of("bass","detail","soft","arcade")){
            Equalizer old=Equalizer.latest;
            tones.update(true,output(),Map.of("wired",name));
            assert old.done && tones.active()==1 && tones.preset().equals(name);
            tones.update(true,output(),Map.of("wired","unknown"));
            assert tones.preset().equals(name);
        }
        set(TYPE_HDMI);
        assert tones.route.equals("hdmi") && tones.preset().equals("off") && tones.active()==0;
        tones.update(true,output(),Map.of("hdmi","speaker"));
        assert tones.preset().equals("off");
        tones.update(true,output(),Map.of("hdmi","detail"));
        assert tones.active()==1 && tones.preset().equals("detail");
        Equalizer dock=Equalizer.latest;
        set(TYPE_HDMI_ARC);set(TYPE_HDMI_EARC);set(TYPE_HDMI,TYPE_HDMI_EARC);
        assert tones.route.equals("hdmi") && Equalizer.latest==dock && !dock.done;
        set(TYPE_USB_HEADSET,TYPE_HDMI);
        assert dock.done && tones.active()==0 && tones.route.equals("other");
        set(TYPE_USB_HEADSET);assert tones.preset().equals("night") && tones.active()==1;
        set(TYPE_HDMI);assert tones.preset().equals("detail") && tones.active()==1;
        set(TYPE_BUILTIN_SPEAKER);assert tones.preset().equals("speaker") && tones.active()==1;
        set(TYPE_USB_HEADSET,TYPE_BUILTIN_SPEAKER);assert tones.active()==0;
        set(9999);assert output().equals("other") && tones.active()==0;
        Build.VERSION.SDK_INT=29;
        set(TYPE_BUILTIN_EARPIECE,TYPE_BUILTIN_SPEAKER);assert tones.active()==1;
        set(TYPE_BUILTIN_SPEAKER,TYPE_WIRED_HEADSET);assert tones.active()==0;
        set(TYPE_BUILTIN_SPEAKER);
        Equalizer.latest.control.accept(Equalizer.latest,false);
        assert tones.status(true).equals("unavailable");
        play(player,12,false);
        for(int id=95;id<=99;id++){
            play(player,id,true);assert tones.status(true).equals("unavailable");play(player,id,false);
        }
        for(int id=1;id<=12;id++)play(player,id,true);
        assert tones.active()==8;
        tones.update(false,"speaker",Map.of());
        tones.update(true,"speaker",Map.of());
        assert tones.active()==0 && tones.status(true).equals("waiting");
        assert Equalizer.made==Equalizer.released;
        assert ToneSessions.level("speaker",100000,(short)-1500,(short)1500)==-675;
        assert ToneSessions.level("night",3200000,(short)-1500,(short)1500)==-775;
        assert ToneSessions.level("warm",100000,(short)-1500,(short)1500)==-90;
        for(String type:List.of("warm","night","clarity","speaker","bass","detail","soft","arcade"))
            for(int hz=20;hz<24000;hz+=25){
                int gain=ToneSessions.level(type,hz*1000,(short)-500,(short)900);
                assert gain>=-500 && gain<=0;
            }
    }
    public static void main(String[] args){new Test().run();}
}
'''
with TemporaryDirectory() as td:
    path=Path(td)/'Test.java'
    path.write_text(body)
    subprocess.run(['javac','--release','17',path],check=True)
    subprocess.run(['java','-ea','-cp',td,'Test'],check=True)
print('PASS DSP ownership, 5 routes including HDMI, ARC and eARC, mixed and unknown bypass, control loss, bounded sessions and level trims')


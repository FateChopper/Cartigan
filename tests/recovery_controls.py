"""Run native controls on a JDK. No renderer, Android settings changes or real device."""
from pathlib import Path
import subprocess
import tempfile

here = Path(__file__).resolve().parent
source = here/'RecoveryControls.java'
if not source.exists():
    source = here.parent/'app/src/main/java/dev/thor/home/RecoveryControls.java'
body = '\n'.join(line for line in source.read_text().splitlines()
    if not line.startswith(('package ', 'import android.', 'import org.json.')))
stubs = """
class Settings {static final String ACTION_ACCESSIBILITY_SETTINGS="access";}
record Intent(String action){}
class SharedPreferences extends java.util.HashMap<String,Object> {
    boolean getBoolean(String key,boolean fallback){return (boolean)getOrDefault(key,fallback);}
    String getString(String key,String fallback){return (String)getOrDefault(key,fallback);}
}
class JSONException extends Exception{}
class JSONArray {
    JSONObject last;
    JSONObject optJSONObject(int i){return last;}
}
class JSONObject extends SharedPreferences {
    JSONArray optJSONArray(String k){return (JSONArray)get(k);}
    boolean isNull(String k){return get(k)==null;}
    JSONObject(){}
    JSONObject(String state) throws JSONException{putAll(AynKeyService.sleep);}
    boolean optBoolean(String k){return getBoolean(k,false);}
    String optString(String k){return getString(k,"");}
    long optLong(String k){return (long)getOrDefault(k,0L);}
}
class KeyboardSetup {
    String key="";
    String state(){return "selected";}
    void action(String id){key=id;}
}
class SessionDsp {
    SharedPreferences data=new SharedPreferences();
    void command(JSONObject json) throws JSONException{data.putAll(json);}
}
class ToneSessions {
    static boolean valid(String route,String preset){return !"speaker".equals(preset)||route.equals("speaker");}
}
class MainActivity {
    static final int MODE_PRIVATE=0;
    SharedPreferences keyboard=new SharedPreferences(),rocker=new SharedPreferences();
    KeyboardSetup setup=new KeyboardSetup();
    SessionDsp dsp=new SessionDsp();
    int launches;
    boolean focus=true;
    SharedPreferences getSharedPreferences(String id,int mode){
        return switch(id) {
            case "cartigan_dsp" -> dsp.data;
            case "cartigan_keyboard" -> keyboard;
            case "cartigan_rocker" -> rocker;
            default -> throw new AssertionError(id);
        };
    }
    boolean isFinishing(){return false;}
    boolean isDestroyed(){return false;}
    boolean hasWindowFocus(){return focus;}
    KeyboardSetup controlKeyboard(){return setup;}
    SessionDsp controlDsp(){return dsp;}
    void startActivity(Intent intent){assert intent.action().equals("access");launches++;}
}
class OutsideVolume {
    static boolean ayn,outside;
    static boolean ayn(MainActivity host){return ayn;}
    static boolean optedIn(MainActivity host){return outside;}
    static void style(MainActivity host, boolean on, String accent, boolean dark){host.rocker.put("themed",on);}
    static void choose(MainActivity host,boolean button,boolean volume){ayn=button;outside=volume;}
}
class AynKeyService {
    static JSONObject sleep=new JSONObject();
    static String sleepState(MainActivity host){return "";}
    static String scope(MainActivity host){return OutsideVolume.outside?"on":"off";}
    static int locks;
    static boolean active(){return sleep.optBoolean("connected")&&OutsideVolume.ayn;}
    static void restore(){OutsideVolume.ayn=false;}
    static boolean configure(MainActivity host,String choice){
        switch(choice) {
            case "ayn" -> OutsideVolume.ayn=true;
            case "on" -> OutsideVolume.outside=true;
            case "off" -> OutsideVolume.outside=false;
            case "settings" -> {return true;}
            default -> throw new AssertionError(choice);
        }
        return !sleep.optBoolean("connected");
    }
    static boolean sleepAction(MainActivity host,String command){
        switch(command) {
            case "on","off" -> sleep.put("enabled",command.equals("on"));
            case "now" -> {locks++;sleep.put("result","locked");}
            case "pauseOn","pauseOff" -> sleep.put("pauseMedia",command.equals("pauseOn"));
            case "startReport","stopReport" -> sleep.put("reporting",command.equals("startReport"));
            case "cancel" -> sleep.put("seconds",0L);
            default -> {sleep.put("seconds",Long.parseLong(command)*60);sleep.put("result","scheduled");}
        }
        return !sleep.optBoolean("connected");
    }
}
"""
test = """
class Check {
    static MainActivity host=new MainActivity();
    static RecoveryControls controls=new RecoveryControls(host);
    static String hit(String id){return controls.act(id,false);}
    static String accept(String id){return controls.act(id,true);}
    static void guard(String section){
        java.util.Set<String> ids=new java.util.HashSet<>();
        for(RecoveryControls.Row row:controls.rows(section)){
            assert ids.add(row.id)&&!row.detail.isBlank()&&!row.label.isBlank();
            if(row.confirm)assert !row.prompt.isBlank()&&!hit(row.id).isEmpty();
        }
    }
    public static void main(String[] args) {
        for(String page:new String[]{"keyboard","buttons","sleep","audio"})guard(page);
        assert !OutsideVolume.ayn&&!OutsideVolume.outside&&host.launches==0;
        assert host.dsp.data.isEmpty()&&AynKeyService.sleep.isEmpty();
        for(String key:new String[]{"test","hardware","settings","picker","lower"}){
            hit("keyboard."+key);assert host.setup.key.equals(key);
        }
        host.focus=false;accept("volume.on");assert !OutsideVolume.outside;host.focus=true;
        accept("volume.on");assert OutsideVolume.outside&&!OutsideVolume.ayn&&host.launches==1;
        accept("ayn.on");assert OutsideVolume.ayn;hit("ayn.off");
        assert !OutsideVolume.ayn&&OutsideVolume.outside;
        accept("sleep.on");accept("sleep.now");assert AynKeyService.locks==0;
        AynKeyService.sleep.put("connected",true);
        accept("ayn.on");hit("volume.off");assert OutsideVolume.ayn&&!OutsideVolume.outside;
        guard("sleep");assert AynKeyService.locks==0;
        assert !accept("sleep.2").isEmpty()&&!accept("sleep.5.extra").isEmpty();
        for(int minute:new int[]{5,15,30,60,90,120}){
            accept("sleep."+minute);assert AynKeyService.sleep.optLong("seconds")==minute*60;
            hit("sleep.cancel");assert AynKeyService.sleep.optLong("seconds")==0;
        }
        assert !hit("sleep.startReport").isEmpty();
        assert !AynKeyService.sleep.optBoolean("reporting");
        accept("sleep.startReport");assert AynKeyService.sleep.optBoolean("reporting");
        JSONArray cycles=new JSONArray();cycles.last=new JSONObject();
        cycles.last.put("ms",3600000L);cycles.last.put("suspended",2700000L);
        cycles.last.put("before",88L);cycles.last.put("after",85L);
        AynKeyService.sleep.put("cycles",cycles);
        assert controls.rows("sleep").stream().anyMatch(row->row.id.equals("sleep.stopReport")&&
                row.detail.contains("75%")&&row.detail.contains("88 → 85%"));
        assert !hit("sleep.stopReport").isEmpty();assert AynKeyService.sleep.optBoolean("reporting");
        accept("sleep.stopReport");assert !AynKeyService.sleep.optBoolean("reporting");
        accept("sleep.pauseOn");assert AynKeyService.sleep.optBoolean("pauseMedia");
        hit("sleep.pauseOff");assert !AynKeyService.sleep.optBoolean("pauseMedia");
        AynKeyService.sleep.put("connected",false);accept("sleep.now");assert AynKeyService.locks==0;
        AynKeyService.sleep.put("connected",true);accept("sleep.now");assert AynKeyService.locks==1;
        hit("sleep.off");accept("sleep.now");assert AynKeyService.locks==1;
        accept("audio.on");assert host.dsp.data.getBoolean("enabled",false);
        for(String route:new String[]{"speaker","usb","bluetooth","wired","hdmi"}){
            hit("audio."+route);assert host.dsp.data.get(route).equals("clarity");
            hit("audio."+route);assert host.dsp.data.get(route).equals("warm");
            hit("audio."+route);assert host.dsp.data.get(route).equals("night");
            hit("audio."+route);assert host.dsp.data.get(route).equals("bass");
            hit("audio."+route);assert host.dsp.data.get(route).equals("detail");
            hit("audio."+route);assert host.dsp.data.get(route).equals("soft");
            hit("audio."+route);assert host.dsp.data.get(route).equals("arcade");
            hit("audio."+route);assert host.dsp.data.get(route).equals("off");
        }
        hit("audio.off");assert !host.dsp.data.getBoolean("enabled",true);
        assert !accept("audio.unknown").isEmpty()&&!accept("keyboard.raw").isEmpty();
    }
}
"""
with tempfile.TemporaryDirectory() as temporary:
    path = Path(temporary)/'Check.java'
    path.write_text(body+stubs+test)
    subprocess.run(['javac','--release','17',str(path)],check=True)
    subprocess.run(['java','-ea','-cp',temporary,'Check'],check=True)
print('PASS native settings, consent isolation, stale controls, keyboard dispatch, sleep guards and EQ routes')

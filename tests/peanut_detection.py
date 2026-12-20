"""Run production alias detection and launcher list merging against a package manager double."""
from pathlib import Path
import subprocess
import tempfile
import xml.etree.ElementTree as ET

main = Path(__file__).resolve().parents[1] / 'app/src/main'
java = main / 'java/dev/thor/home'
manifest = ET.parse(main / 'AndroidManifest.xml')
android = '{http://schemas.android.com/apk/res/android}'
visible = {row.get(android+'name') for row in manifest.findall('queries/package')}
assert {'dev.nxnative.android.peanuts','dev.nxnative.android','dev.nxnative.android.play'} <= visible
assert not any(p.get(android+'name')=='android.permission.QUERY_ALL_PACKAGES'
               for p in manifest.findall('uses-permission'))

source=(java/'Emulators.java').read_text()
peanuts=(java/'Peanuts.java').read_text()
pocket=(java/'PocketApps.java').read_text()
shared=pocket[pocket.index('    static boolean available('):pocket.index('    private ComponentName eligible')]
host="""
import java.util.*;
record ComponentName(String pkg,String name){ String getPackageName(){return pkg;} }
class ApplicationInfo {
    static int FLAG_SUSPENDED=1;
    boolean enabled=true;
    int flags;
}
class ActivityInfo {
    boolean exported=true,enabled=true;
    ApplicationInfo applicationInfo=new ApplicationInfo();
    String name, packageName, permission, targetActivity="dev.nxnative.android.FrontendLaunch";
}
class Intent {
    static String ACTION_MAIN="main",CATEGORY_LAUNCHER="launcher";
    ComponentName target;
    Map<String,String> extras=new HashMap<>();
    Intent(){}
    ComponentName getComponent(){return target;}
    Intent(String action){}
    Intent setComponent(ComponentName c){target=c;return this;}
    Intent putExtra(String key,String value){extras.put(key,value);return this;}
    Intent addCategory(String value){return this;}
}
class ResolveInfo {
    ActivityInfo activityInfo=new ActivityInfo();
    ResolveInfo(){}
    ResolveInfo(String pkg){activityInfo.packageName=pkg;activityInfo.name=pkg+".Main";}
    String loadLabel(PackageManager pm){return activityInfo.name;}
    static class DisplayNameComparator implements Comparator<ResolveInfo>{
        DisplayNameComparator(PackageManager pm){}
        public int compare(ResolveInfo a,ResolveInfo b){return 0;}
    }
}
class Context {
    String getPackageName(){return "dev.thor.cartigantest";}
    int checkSelfPermission(String permission){return permission.equals("granted")?0:-1;}
}
class PocketApps {
""" + shared + """
}
class PackageManager {
    static final int PERMISSION_GRANTED=0;
    Map<ComponentName,ActivityInfo> installed=new HashMap<>();
    List<ResolveInfo> entries=new ArrayList<>();
    boolean deny;
    static class NameNotFoundException extends Exception{}
    ActivityInfo getActivityInfo(ComponentName component,int flags)throws NameNotFoundException{
        if(deny)throw new SecurityException();
        if(!installed.containsKey(component))throw new NameNotFoundException();
        return installed.get(component);
    }
    ActivityInfo add(String pkg,String name){
        ActivityInfo a=new ActivityInfo();
        a.name=name; a.packageName=pkg;
        installed.put(new ComponentName(pkg,name),a);
        return a;
    }
    List<ResolveInfo> queryIntentActivities(Intent i,int flags){return entries;}
    Map<String,Intent> defaults=new HashMap<>();
    int queries;
    Intent getLaunchIntentForPackage(String pkg){queries++;return defaults.get(pkg);}
}
class JSONException extends Exception{}
class JSONObject extends HashMap<String,Object>{
    public JSONObject put(String k,Object v){super.put(k,v);return this;}
    boolean optBoolean(String k){return Boolean.TRUE.equals(get(k));}
}
class JSONArray extends ArrayList<Object>{
    JSONArray(){}
    JSONArray(Collection<?> values){super(values);}
    void put(JSONObject item){add(item);}
}
class PeanutRecents {
    static List<String> read(Context context,String pkg){return List.of("010074A01BF12000");}
}
""" + peanuts[peanuts.index('final class Peanuts'):] + """
class Check extends Context {
    PackageManager pm=new PackageManager();
    Check activity=this;
    String getPackageName(){return "dev.thor.cartigantest";}
""" + source[source.index('    private static final Map'):source.index('    Emulators(Activity')] + source[
    source.index('    private List<ResolveInfo> launchers()'):source.index('    // Query once on the worker')
] + """
    Intent last;
    void startActivity(Intent i){last=i;}
""" + source[source.index('    String launchPeanut('):source.index('    String launch(String uri')] + """
    void test(){
        String release="dev.nxnative.android.peanuts", test="dev.nxnative.android",
               play=test+".play", fork=test+".nightly", spoof="unrelated.peanuts",
               stable="dev.peanuts.launch.LaunchActivity", system="Peanuts Native";
        String eden="dev.eden.eden_emulator";
        ResolveInfo player=new ResolveInfo(eden);
        pm.entries.add(null);
        pm.entries.add(new ResolveInfo(activity.getPackageName()));
        pm.entries.add(player);
        player.activityInfo.permission="private";
        assert choices("Switch",false).isEmpty() && !apps().contains(eden);
        player.activityInfo.permission="granted";
        assert choices("Switch",true).equals(List.of(eden)) && apps().contains(eden);
        player.activityInfo.applicationInfo.flags=ApplicationInfo.FLAG_SUSPENDED;
        assert choices("Switch",false).isEmpty() && enabledLaunchers().isEmpty();
        player.activityInfo.applicationInfo.flags=0;
        player.activityInfo.applicationInfo.enabled=false;
        assert choices("Switch",true).isEmpty() && !apps().contains(eden);
        pm.entries.clear();
        String multi="mock.multiple";
        ResolveInfo game=new ResolveInfo(multi), setup=new ResolveInfo(multi);
        game.activityInfo=pm.add(multi,"Game");
        setup.activityInfo=pm.add(multi,"Setup");
        pm.entries.add(game);
        pm.entries.add(game);
        pm.queries=0;
        assert apps().contains("title=Game") && pm.queries==0;
        pm.entries.add(setup);
        pm.entries.add(game);
        Intent defaultIntent=new Intent().setComponent(new ComponentName(multi,"Setup"));
        pm.defaults.put(multi,defaultIntent);
        String catalog=apps();
        assert catalog.contains("title=Setup") && !catalog.contains("title=Game") && pm.queries==1:catalog;
        assert appTarget(multi,defaultIntent)==setup.activityInfo;
        setup.activityInfo.permission="blocked";
        assert appTarget(multi,defaultIntent)==null;
        setup.activityInfo.permission=null;
        setup.activityInfo.applicationInfo.flags=ApplicationInfo.FLAG_SUSPENDED;
        assert appTarget(multi,defaultIntent)==null;
        setup.activityInfo.applicationInfo.flags=0;
        defaultIntent.setComponent(new ComponentName("another.package","Setup"));
        assert appTarget(multi,defaultIntent)==null && !apps().contains(multi);
        pm.defaults.clear();
        assert !apps().contains(multi);
        pm.entries.clear();
        pm.add(spoof,stable);
        pm.entries.add(new ResolveInfo(spoof));
        pm.add(play,play+".Launch");
        pm.add(test+".lookalike",stable).targetActivity="unrelated.Handler";
        pm.entries.add(new ResolveInfo(test+".lookalike"));
        assert choices(system,false).isEmpty() && Peanuts.frontend(pm,spoof)==null;
        String plus=release+".plus";
        ActivityInfo extra=pm.add(plus,plus+".Launch");
        assert choices(system,false).equals(List.of(plus));
        assert apps().contains("peanutRecent=[010074A01BF12000]");
        extra.targetActivity="unrelated.Handler";
        assert Peanuts.frontend(pm,plus)==null && !apps().contains("peanutRecent");
        ActivityInfo legacy=pm.add(test,test+".Launch");
        assert choices(system,true).equals(List.of(test));
        String hidden=apps();
        assert hidden.contains("id="+test+",") && hidden.contains("shortcutOnly=true"):hidden;
        ActivityInfo first=pm.add(release,stable);
        pm.add(play,stable); pm.add(fork,stable);
        pm.entries.add(new ResolveInfo(fork)); pm.entries.add(new ResolveInfo(fork));
        assert choices(system,false).equals(List.of(release,test,play,fork));
        assert Peanuts.frontend(pm,release).name().equals(stable);
        String list=apps();
        assert list.indexOf("id="+fork)==list.lastIndexOf("id="+fork);
        String title="040074a01bf12000";
        for(Object bad:new Object[]{null,1234567890123456L,title+"0",title.substring(1),"040074x01bf12000"}){
            assert !launchPeanut(release,bad).isEmpty() && last==null;
        }
        for(String pkg:List.of(spoof,test+".lookalike",fork+"/Other",test+".hidden")){
            if(pkg.endsWith(".hidden"))pm.add(pkg,stable);
            assert !launchPeanut(pkg,title).isEmpty() && last==null;
        }
        for(String pkg:List.of(release,test,play,fork)){
            assert launchPeanut(pkg,title).isEmpty();
            assert last.target.equals(Peanuts.frontend(pm,pkg));
            assert last.extras.equals(Map.of("title_id","040074A01BF12000"));
            last=null;
        }
        first.enabled=false;
        assert !launchPeanut(release,title).isEmpty() && last==null; assert Peanuts.frontend(pm,release)==null;
        first.enabled=true; first.exported=false; assert Peanuts.frontend(pm,release)==null;
        first.exported=true; first.permission="private"; assert Peanuts.frontend(pm,release)==null;
        first.permission=null; first.applicationInfo.enabled=false; assert Peanuts.frontend(pm,release)==null;
        first.applicationInfo.enabled=true; first.applicationInfo.flags=1;
        assert Peanuts.frontend(pm,release)==null;
        pm.add(release,release+".Launch");
        assert Peanuts.frontend(pm,release).name().equals(release+".Launch");
        legacy.enabled=false; assert !choices(system,false).contains(test);
        pm.deny=true; assert choices(system,false).isEmpty();
        pm.deny=false; pm.installed.clear();
        assert choices(system,false).isEmpty() && !apps().contains("shortcutOnly=true");
    }
    public static void main(String[] args){new Check().test();}
}
"""
with tempfile.TemporaryDirectory() as directory:
    fixture=Path(directory)/'Check.java'
    fixture.write_text(host)
    subprocess.run(['javac','--release','17',fixture],check=True)
    subprocess.run(['java','-ea','-cp',directory,'Check'],check=True)
print('PASS Explicit queries, both aliases, hidden packages, variant checks, priority, disabled, denied and removed builds')

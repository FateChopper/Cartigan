"""Portable PocketApps discovery and revalidation checks using Python 3 and JDK 17.
No Android SDK, emulator or network required. Does not exercise icon rendering or input.
"""
import subprocess
import tempfile
from pathlib import Path
from xml.etree import ElementTree as ET

base = Path(__file__).resolve().parents[1] / 'app/src/main'
android = '{http://schemas.android.com/apk/res/android}'
pocket, = [a for a in ET.parse(base/'AndroidManifest.xml').iter('activity')
           if a.get(android+'name') == '.PocketActivity']
assert pocket.get(android+'exported') == 'false' and not pocket.findall('intent-filter')
src = (base/'java/dev/thor/home/PocketApps.java').read_text()
methods = src[src.index('final class PocketApps'):src.index('    Bitmap icon')]
java = """
import java.util.*;
import java.text.Collator;
""" + (Path(__file__).resolve().parents[1]/"app/src/main/java/dev/thor/home/PocketQuery.java").read_text().split("package dev.thor.home;")[1] + """
class Test {
    record ComponentName(String getPackageName, String name){}
    static class Context {
        Context getApplicationContext(){return this;}
        PackageManager pm = new PackageManager();
        PackageManager getPackageManager(){return pm;}
        String getPackageName(){return "self";}
        int checkSelfPermission(String p){return "allowed".equals(p)?0:-1;}
    }
    static class PackageManager {
        static final int PERMISSION_GRANTED=0;
        List<ResolveInfo> apps=new ArrayList<>();
        List<ResolveInfo> queryIntentActivities(Intent i,int flags){
            assert i.main && i.category && flags==0;
            return apps;
        }
    }
    static class ApplicationInfo {
        static final int FLAG_SUSPENDED=1;
        int flags;
        boolean enabled=true;
    }
    static class ActivityInfo {
        boolean enabled=true,exported=true;
        ApplicationInfo applicationInfo=new ApplicationInfo();
        String packageName,name="component",permission;
    }
    static class ResolveInfo {
        ActivityInfo activityInfo=new ActivityInfo();
        ResolveInfo(String p){activityInfo.packageName=p;}
        String loadLabel(PackageManager pm){return activityInfo.packageName;}
    }
    static class Intent {
        static int FLAG_ACTIVITY_NEW_TASK=1, FLAG_ACTIVITY_RESET_TASK_IF_NEEDED=2,
                   ACTION_MAIN=3, CATEGORY_LAUNCHER=4;
        boolean main,category;
        ComponentName target;
        Intent(int a){main=a==3;}
        Intent addCategory(int c){category=c==4;return this;}
        Intent setPackage(String p){return this;}
        Intent addFlags(int f){assert f==3;return this;}
        static Intent makeMainActivity(ComponentName c){
            Intent i=new Intent(3);i.target=c;return i;
        }
    }
    static """ + methods + """
    }
    public static void main(String[] args){
        Locale.setDefault(Locale.ROOT);
        Context c=new Context();
        PocketApps apps=new PocketApps(c);
        var all=c.pm.apps;
        for(String p:List.of("z","self","z","a","disabled","private","privileged","missing"))
            all.add(new ResolveInfo(p));
        all.get(4).activityInfo.enabled=false;
        all.get(5).activityInfo.exported=false;
        all.get(6).activityInfo.permission="private";
        all.get(7).activityInfo.applicationInfo=null;
        all.add(null);
        var list=apps.list();
        assert list.size()==2 && list.get(0).title.equals("a");
        var entry=list.get(0);
        assert apps.resolve(entry).target.equals(entry.component);
        all.get(3).activityInfo.applicationInfo.flags=ApplicationInfo.FLAG_SUSPENDED;
        assert apps.resolve(entry)==null && apps.list().size()==1;
        all.get(3).activityInfo.applicationInfo.flags=0;
        assert apps.resolve(entry)!=null;
        all.get(3).activityInfo.exported=false;
        assert apps.resolve(entry)==null;
        all.get(6).activityInfo.permission="allowed";
        assert apps.list().size()==2;
        all.clear();
        assert apps.resolve(list.get(1))==null && apps.list().isEmpty();
        System.out.println("Pocket catalogue passed MAIN/LAUNCHER scope, self and duplicate filtering, disabled, private, permission, missing metadata, sorting, explicit target, revoked export, removal and empty list");
    }
}
"""
with tempfile.TemporaryDirectory() as folder:
    path = Path(folder)/'Test.java'
    path.write_text(java)
    subprocess.run(['javac',str(path)],check=True)
    subprocess.run(['java','-ea','-cp',folder,'Test'],check=True)

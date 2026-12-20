"""Run the recent-title reader with an isolated Android shortcut manager double."""
from pathlib import Path
import subprocess
import tempfile

source = Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home/PeanutRecents.java'
fixture = '''
import java.util.*;
import java.util.regex.*;
record UserHandle(int value) {}
class Process { static UserHandle myUserHandle(){return new UserHandle(1);} }
record ShortcutInfo(String getId, String getPackage, UserHandle getUserHandle,
                    boolean isDynamic, boolean isEnabled) {}
class Context {
    LauncherApps apps = new LauncherApps();
    LauncherApps getSystemService(Class<?> klass){return apps;}
}
class LauncherApps {
    boolean host, revoked;
    int queries;
    List<ShortcutInfo> rows = new ArrayList<>();
    boolean hasShortcutHostPermission(){return host;}
    static class ShortcutQuery {
        static final int FLAG_MATCH_DYNAMIC = 1;
        String pkg;
        int flags;
        ShortcutQuery setPackage(String p){pkg=p;return this;}
        ShortcutQuery setQueryFlags(int f){flags=f;return this;}
    }
    List<ShortcutInfo> getShortcuts(ShortcutQuery query,UserHandle user){
        queries++;
        if(revoked)throw new SecurityException();
        assert query.pkg.equals(Check.pkg) && query.flags==1 && user.equals(Process.myUserHandle());
        return rows;
    }
}
''' + source.read_text()[source.read_text().index('final class PeanutRecents {'):] + '''
class Check {
    static final String pkg="dev.nxnative.android.peanuts";
    public static void main(String[] args) {
        Context c=new Context();
        LauncherApps apps=c.apps;
        assert PeanutRecents.read(c,pkg).isEmpty() && apps.queries==0;
        apps.host=apps.revoked=true;
        assert PeanutRecents.read(c,pkg).isEmpty() && apps.queries==1;
        apps.revoked=false;
        UserHandle user=Process.myUserHandle();
        String key="010074A01BF12000";
        apps.rows.add(new ShortcutInfo(key,pkg,new UserHandle(2),true,true));
        apps.rows.add(new ShortcutInfo(key,pkg+".other",user,true,true));
        apps.rows.add(new ShortcutInfo(key,pkg,user,true,false));
        apps.rows.add(new ShortcutInfo(key,pkg,user,false,true));
        for(String invalid: List.of("unsafe-"+key,key+"1","010074A01BF12800","010074A01BF13001"))
            apps.rows.add(new ShortcutInfo(invalid,pkg,user,true,true));
        assert PeanutRecents.read(c,pkg).isEmpty();
        for(String good: List.of(key,"game_"+key.toLowerCase(Locale.ROOT),"010074A01BF14000",
                "010074A01BF16000","010074A01BF18000","010074A01BF1A000"))
            apps.rows.add(new ShortcutInfo(good,pkg,user,true,true));
        assert PeanutRecents.read(c,pkg).equals(List.of(key,"010074A01BF14000","010074A01BF16000","010074A01BF18000"));
    }
}
'''
with tempfile.TemporaryDirectory() as workspace:
    path = Path(workspace)/'Check.java'
    path.write_text(fixture)
    subprocess.run(['javac','--release','17',path],check=True)
    subprocess.run(['java','-ea','-cp',workspace,'Check'],check=True)
print('PASS launcher rights, package and user ownership, disabled shortcuts, base IDs and result limit')

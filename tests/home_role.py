"""Check Home filters and run MainActivity's Home methods with simulated Android services, JDK 17."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess
import xml.etree.ElementTree as ET

root = Path(__file__).resolve().parents[1] / 'app/src/main'
a = '{http://schemas.android.com/apk/res/android}'
activity, = [act for act in ET.parse(root/'AndroidManifest.xml').iter('activity')
             if act.get(a+'name') == '.MainActivity']
assert activity.get(a+'launchMode') == 'singleTask' and activity.get(a+'exported') == 'true'
filters = [{c.get(a+'name') for c in f.findall('category')}
           for f in activity.findall('intent-filter')
           if any(i.get(a+'name') == 'android.intent.action.MAIN' for i in f.findall('action'))]
assert {'android.intent.category.HOME','android.intent.category.DEFAULT'} in filters
assert {'android.intent.category.LAUNCHER'} in filters
src = (root/'java/dev/thor/home/MainActivity.java').read_text()
methods = src[src.index('private boolean homeChooserOpen'):src.index('@Override protected void onResume()')]
result = next(line for line in src.splitlines() if 'if(req==8372)' in line)
resume = src.split('super.onResume();')[1].split('running=true;')[0]
assert 'homeChooserOpen=false;' in resume and 'if(ready) reportHome();' in resume
assert 'case "ready": ready=true; reportHome();' in src
mock = '''
class RoleTest {
    boolean running=true, missing;
    String state;
    int prompts, settings;
    static class RoleManager {
        static final String ROLE_HOME="home";
        boolean available=true,held,fail;
        boolean isRoleAvailable(String role){return available;}
        boolean isRoleHeld(String role){return held;}
        Intent createRequestRoleIntent(String role){
            if(fail)throw new SecurityException();
            return new Intent(role);
        }
    }
    RoleManager roles=new RoleManager();
    RoleManager getSystemService(Class<RoleManager> c){return roles;}
    static class Settings {static final String ACTION_HOME_SETTINGS="settings";}
    record Intent(String action){}
    void startActivity(Intent i){
        if(missing)throw new RuntimeException();
        assert i.action().equals("settings");
        settings++;
    }
    void startActivityForResult(Intent i,int req){
        assert req==8372 && i.action().equals("home");
        prompts++;
    }
    void emit(String key,String value){state=key+":"+value;}
    void result(int req,int result){
''' + result + '}\n' + methods.replace('android.app.role.RoleManager','RoleManager') + '''
    void test(){
        reportHome();assert state.equals("homeState:available");
        running=false;requestHome();openHomeSettings();assert prompts==0 && settings==0;
        running=true;requestHome();requestHome();openHomeSettings();assert prompts==1 && settings==0;
        result(8372,0);assert state.equals("homeState:available") && !homeChooserOpen;
        requestHome();roles.held=true;result(8372,-1);
        assert prompts==2 && state.equals("homeState:held");
        requestHome();assert settings==1 && prompts==2;
        homeChooserOpen=false;roles.held=false;roles.fail=true;requestHome();assert settings==2;
        homeChooserOpen=false;roles=null;reportHome();assert state.equals("homeState:unknown");
        missing=true;requestHome();assert state.startsWith("status:") && !homeChooserOpen;
    }
    public static void main(String[] args){new RoleTest().test();}
}
'''
with TemporaryDirectory() as tmp:
    path = Path(tmp)/'RoleTest.java'
    path.write_text(mock)
    subprocess.run(['java','-ea',str(path)],check=True)
print('Home manifest, resume hooks and simulated role selection, repeat, cancellation, grant and fallback passed')

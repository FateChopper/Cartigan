"""Exercise exact repeated-Home handler with a Java lifecycle double (JDK 17)."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess

src=(Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home/MainActivity.java').read_text()
handler=src[src.index('private boolean pendingHome'):src.index('private String seatedToken')]
back=src[src.index('@Override public void onBackPressed'):src.index('@Override public void onWindowFocusChanged')]
assert handler.index('super.onNewIntent(intent);') < handler.index('setIntent(intent);')
resume=src.split('super.onResume();')[1].split('protected void onPause()')[0]
assert resume.index('emit("resume","")') < resume.index('deliverHome();')
stop=src[src.index('protected void onStop()'):src.index('public void onTrimMemory(')]
assert 'leavingForLaunch=departed;' in src
assert stop.index('leavingForLaunch=false;') < stop.index('super.onStop();')
java="""
class IntentTest extends Parent {
    boolean running,ready,dispatching,homeChooserOpen,playing;
    int events, deskBack;
    IntentTest desk;
    void back(){deskBack++;}
    IntentTest media=this, hardware=this;
    Object pad=new Object();
    boolean cancelTestKey(){return false;}
    boolean active(){return playing;}
    void emit(String key,String data){
        assert key.equals("homePressed") && data.isEmpty() || key.equals("input") && data.equals("b");
        events++;
    }
""" + handler + back + """
    void cycle(Intent intent){
        running=false;
        if(intent!=null)onNewIntent(intent);
        running=true;
        deliverHome();
    }
    void test(){
        // Exercise the real Back handler after both possible singleTask re-entry paths.
        for(String first:new String[]{"home","launcher"}){
            for(String last:new String[]{"home","launcher"}){
                IntentTest entry=new IntentTest();
                entry.setIntent(new Intent("main",first));
                entry.onNewIntent(new Intent("main",last));
                entry.desk=entry;entry.onBackPressed();
                assert entry.deskBack==1 && entry.exits==0 && entry.events==0;
                entry.desk=null;
                entry.onBackPressed();
                assert entry.exits==(last.equals("home")?0:1) && entry.events==0;
                entry.pad=null;entry.onBackPressed();assert entry.events==1;
            }
        }
        Intent home=new Intent("main","home");
        cycle(null);cycle(home);ready=true;cycle(null);
        cycle(new Intent("main","launcher"));cycle(new Intent("view","home"));
        dispatching=true;cycle(home);dispatching=false;
        leavingForLaunch=true;cycle(home);
        homeChooserOpen=true;cycle(home);homeChooserOpen=false;
        playing=true;cycle(home);playing=false;
        assert events==0;
        cycle(home);cycle(null);assert events==1;
        onNewIntent(home);onNewIntent(home);deliverHome();assert events==2;
        onNewIntent(home);playing=true;deliverHome();playing=false;cycle(null);assert events==2;
    }
    public static void main(String[] args){new IntentTest().test();}
}
class Parent {
    Intent current;
    int exits;
    Intent getIntent(){return current;}
    void setIntent(Intent intent){current=intent;}
    protected void onNewIntent(Intent i){}
    public void onBackPressed(){exits++;}
}
record Intent(String getAction,String category){
    static final String ACTION_MAIN="main",CATEGORY_HOME="home";
    boolean hasCategory(String c){return c.equals(category);}
}
"""
with TemporaryDirectory() as d:
    path=Path(d)/'IntentTest.java'
    path.write_text(java)
    subprocess.run(['java','-ea',str(path)],check=True)
print('Repeated Home lifecycle mock passed, including ordinary return, media, role and launch suppression')

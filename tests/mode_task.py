"""Exercise the cold start chooser without any Android or WebView dependencies."""
from pathlib import Path
import re,subprocess,tempfile
root=Path(__file__).resolve().parents[1]
src=(root/'app/src/main/java/dev/thor/home/StartupMode.java').read_text()
assert not re.search(r'\b(?:getIntent|setResult|onNewIntent|startActivity|getData|loadUrl|getExtras|Emulators|prepare|drawn|failed)\s*\(',src)
code="""
import java.util.function.*;
class Bundle {}
class WindowManager {static class LayoutParams{static int FLAG_SECURE=3;}}
class FrameLayout {FrameLayout(Object a){}void setBackground(Object b){}}
class PocketStyle {static Object background(){return null;}}
class Window {void addFlags(int x){assert x==3;}}
class Toast {
 static int LENGTH_SHORT=0;
 static Toast makeText(Activity a,String text,int n){return new Toast();}
 void show(){}
}
class Activity {
 Activity getPackageManager(){return this;}
 Activity getPackageInfo(String key,int flags)throws Missing{return this;}
 String getPackageName(){return "test";}
 long getLongVersionCode(){return 177L;}
 static class Missing extends Exception{}
 static int MODE_PRIVATE=0;
 boolean finished,destroyed;
 void onCreate(Bundle b){}
 void setContentView(Object v){}
 void onPause(){}
 void onResume(){}
 boolean isDestroyed(){return destroyed;}
 boolean isFinishing(){return finished;}
 void finish(){assert !finished;finished=true;}
 Object getSharedPreferences(String s,int n){assert s.equals("cartigan.startup");return this;}
}
class StartupRecord {
 static boolean mode;static int writes;
 static boolean retry;
 StartupRecord(Object prefs,long code){assert code==177;}
 boolean needsRetry(){return retry;}
 String nextStart(boolean light){return light?"Native Home":retry?"Retry Cartigan":"Full library";}
 boolean nativeHome(){return mode;}
 void nativeHome(boolean yes){mode=yes;writes++;}
}
class ConsoleDialog {
 static ConsoleDialog visible;
 Consumer<ConsoleDialog> done; BiConsumer<ConsoleDialog,Integer> accept;boolean cancel;
 String next;
 Window getWindow(){return new Window();}
 void setOnDismissListener(Consumer<ConsoleDialog> c){done=c;}
 void show(){visible=this;}
 void focusCancel(){cancel=true;}
 void dismiss(){done.accept(this);}
 static class Builder {
   ConsoleDialog d=new ConsoleDialog();
   Builder(Object ctx){}
   Builder setTitle(String s){return this;}
   Builder setMessage(String s){assert s.contains("Retry Cartigan")==StartupRecord.retry;return this;}
   Builder setNegativeButton(String label,Object o){assert o==null && label.equals("Cancel");return this;}
   Builder setNeutralButton(String label,BiConsumer<ConsoleDialog,Integer> cb){d.next=label;d.accept=cb;return this;}
   ConsoleDialog create(){return d;}
 }
}
""" + src[src.index("public final class"):].replace("public final class","final class").replace("android.content.pm.PackageManager.NameNotFoundException","Missing") + """
class Test {
 public static void main(String[] args){
   for(boolean retry:new boolean[]{true,false})for(boolean initial:new boolean[]{false,true})for(int action=0;action<4;action++){
     StartupRecord.retry=retry;StartupRecord.mode=initial;
     int before=StartupRecord.writes;
     StartupMode m=new StartupMode();m.onCreate(null);m.onResume();
     ConsoleDialog d=ConsoleDialog.visible;
     assert d.cancel && d.next.equals(initial?"Use Full library":"Use Native Home");
     if(action==0)d.dismiss();
     if(action==1)m.onPause();
     if(action==2)StartupRecord.mode=!initial;
     d.accept.accept(d,-3);d.accept.accept(d,-3);
     assert StartupRecord.writes==before+(action==3?1:0);
     assert StartupRecord.mode==(action<2?initial:!initial);
   }
 }
}"""
with tempfile.TemporaryDirectory() as tmp:
    path=Path(tmp)/'Test.java'
    path.write_text(code)
    subprocess.run(['javac',path],check=True)
    subprocess.run(['java','-ea','-cp',tmp,'Test'],check=True)
print('PASS native mode chooser, cancel-first, stale tap, changed preference, single submission and restore')


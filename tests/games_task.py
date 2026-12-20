"""Run the isolated game shortcut lifecycle against an interruptible dialog double."""
from pathlib import Path
import re,subprocess,sys,tempfile
root=Path(__file__).resolve().parents[1]
src=(root/'app/src/main/java/dev/thor/home/GamesActivity.java').read_text()
assert not re.search(r'\b(?:getIntent|setResult|onNewIntent|startActivity|WebView|loadUrl|getExtras|Emulators)\b',src)
shelf=(root/'app/src/main/java/dev/thor/home/RescueLibrary.java').read_text()
assert shelf.count('storage.loadShelf();')==1 and 'storage.load();' not in shelf
load=shelf[shelf.index('    private boolean attachedOnce;'):shelf.index('    private void receive(')]
assert 'onAttachedToWindow()' in load
subprocess.run([sys.executable,root/'tests/shortcut.py','--source-only'],check=True)
model="""
import java.util.function.Consumer;
class Bundle {}
class WindowManager {static class LayoutParams{static int FLAG_SECURE=3;}}
class Window {int flags;void addFlags(int x){flags|=x;}}
class Toast {
 static int LENGTH_SHORT=0,notes;
 static Toast makeText(Activity a,String text,int n){return new Toast();}
 void show(){notes++;}
}
class Activity {
 Window window=new Window();boolean finished,destroyed;
 void onCreate(Bundle b){}
 void onPause(){}
 void onResume(){}
 Window getWindow(){return window;}
 boolean isDestroyed(){return destroyed;}
 boolean isFinishing(){return finished;}
 void finish(){assert !finished;finished=true;}
}
class RescueLibrary {
 static RescueLibrary latest;
 static int shows;
 static boolean fail;
 Consumer<Object> listener;
 Window window=new Window();boolean closed;
 RescueLibrary(Activity activity){latest=this;}
 Window getWindow(){return window;}
 void setOnDismissListener(Consumer<Object> cb){listener=cb;}
 void show(){assert window.flags==3;shows++;if(fail)throw new RuntimeException();}
 void dismiss(){if(fail)return;assert !closed;closed=true;listener.accept(this);}
}
""" + src[src.index("public final class"):].replace("public final class","final class") + """
class Host { void onAttachedToWindow(){} }
class Attachment extends Host {
 Attachment storage=this;
 int loads;
 boolean closed;
 void loadShelf(){loads++;}
""" + load + """
}
class Test {
 public static void main(String[] args){
   Attachment ok=new Attachment(),gone=new Attachment();
   assert ok.loads==0;
   ok.onAttachedToWindow();ok.onAttachedToWindow();
   gone.closed=true;gone.onAttachedToWindow();
   assert ok.loads==1&&gone.loads==0;
   for(int scenario=0;scenario<5;scenario++){
     GamesActivity a=new GamesActivity();a.onCreate(new Bundle());assert a.window.flags==3;
     if(scenario==2)a.finished=true;
     if(scenario==3)a.destroyed=true;
     RescueLibrary.fail=(scenario==4);int count=RescueLibrary.shows;
     a.onResume();a.onResume();
     if(scenario==2||scenario==3){assert RescueLibrary.shows==count;continue;}
     assert RescueLibrary.shows==count+1;
     RescueLibrary current=RescueLibrary.latest;
     if(scenario==0)current.dismiss();
     a.onPause();
     assert (current.closed||RescueLibrary.fail)&&a.finished;
     current.listener.accept(current);
     a.onResume();assert RescueLibrary.shows==count+1;
   }
   assert Toast.notes==1;
 }
}"""
with tempfile.TemporaryDirectory() as tmp:
    path=Path(tmp)/'Test.java'
    path.write_text(model)
    subprocess.run(['javac',path],check=True)
    subprocess.run(['java','-ea','-cp',tmp,'Test'],check=True)
print('PASS direct game shelf, no caller input, dismissal, interruption and rejected startup')


"""Single-owner routing for the game shelf, search dialog and launch confirmation."""
from pathlib import Path
import subprocess,tempfile
java=Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
shelf=(java/'RescueLibrary.java').read_text()
service=(java/'AynKeyService.java').read_text()
assert 'ShelfRocker.install(owner, this);' in shelf
assert 'volume.key(this, event, localVolume())' in service
assert 'WindowManager.LayoutParams.FLAG_SECURE' in (java/'GamesActivity.java').read_text()
for name in ('editor','question'):
    assert shelf.index(f'ShelfRocker.prepareChild(owner, this, {name});') < shelf.index(f'{name}.show();')
assert shelf.index('question.show();')<shelf.index('question.focusCancel();')
source=(java/'ShelfRocker.java').read_text()
source=source[source.index('final class ShelfRocker'):].replace('android.R.id.content','42')
suite="""
import java.util.*;
class Activity {
    boolean ending,gone;
    boolean isFinishing(){return ending;}
    boolean isDestroyed(){return gone;}
}
interface DialogInterface {
    interface OnKeyListener {boolean onKey(DialogInterface t,int code,KeyEvent e);}
}
class KeyEvent {
    static final int KEYCODE_VOLUME_UP=24, KEYCODE_VOLUME_DOWN=25, KEYCODE_VOLUME_MUTE=164;
    final int code;
    KeyEvent(int code){this.code=code;}
    int getKeyCode(){return code;}
}
class View {boolean focused;boolean hasWindowFocus(){return focused;}}
class FrameLayout extends View {}
class WindowManager {
    static class LayoutParams {static final int FLAG_SECURE=8;int flags=4;}
    LayoutParams params=new LayoutParams();
    LayoutParams getAttributes(){return params;}
    void addFlags(int flags){params.flags|=flags;}
    View decor=new View();
    View getDecorView(){return decor;}
}
class Dialog implements DialogInterface {
    WindowManager window=new WindowManager();
    View frame=new FrameLayout();
    boolean shown;
    boolean isShowing(){return shown;}
    WindowManager getWindow(){return window;}
    View findViewById(int id){assert id==42;return frame;}
    OnKeyListener listener;
    void setOnKeyListener(OnKeyListener listener){this.listener=listener;}
    boolean send(int code){return listener.onKey(this,code,new KeyEvent(code));}
}
class ConsoleDialog extends Dialog {
    static int buttons;
    static boolean pad(DialogInterface t,int code,KeyEvent event){
        if(code!=96 && code!=97)return false;
        buttons++;return true;
    }
}
class OutsideVolume {
    static boolean theme=true;
    static void restoreMeter(Activity a,VolumeMeter meter){meter.enabled=theme;}
}
class VolumeMeter {
    static int created,adjusted;
    boolean enabled;
    VolumeMeter(FrameLayout frame){created++;}
    boolean key(KeyEvent event){if(!enabled)return false;adjusted++;return true;}
}
""" + source + """
class Cases {
    public static void main(String[] args){
        Activity owner=new Activity();
        for(boolean secure:new boolean[]{false,true}){
            for(boolean accessibility:new boolean[]{false,true}){
                Dialog parent=new Dialog();
                if(secure)parent.window.addFlags(8);
                ShelfRocker.install(owner,parent);
                assert !ShelfRocker.focused() && !parent.send(24);
                parent.shown=true;
                assert !ShelfRocker.focused() && !parent.send(24);
                parent.window.decor.focused=true;
                assert ShelfRocker.focused();
                assert !parent.send(96);
                assert parent.send(24);
                parent.window.decor.focused=false;
                for(Dialog child:new Dialog[]{new Dialog(),new ConsoleDialog()}){
                    ShelfRocker.prepareChild(owner,parent,child);
                    assert child.window.params.flags==(secure?12:4);
                    assert !child.send(24);
                    child.shown=true;
                    child.window.decor.focused=true;
                    int before=VolumeMeter.adjusted, made=VolumeMeter.created;
                    for(int key:new int[]{24,25,164}){
                        boolean filtered=accessibility && ShelfRocker.filteredVolume(new KeyEvent(key));
                        assert filtered==accessibility && !parent.send(key);
                        assert filtered || child.send(key);
                    }
                    assert !ShelfRocker.filteredVolume(new KeyEvent(96));
                    assert VolumeMeter.created==made+1 && VolumeMeter.adjusted==before+3;
                    assert !child.send(10);
                    assert child.send(96)==(child instanceof ConsoleDialog);
                    assert child.send(97)==(child instanceof ConsoleDialog);
                    child.window.decor.focused=false;
                    assert !ShelfRocker.focused() && !child.send(25) && !parent.send(25);
                    assert !ShelfRocker.filteredVolume(new KeyEvent(25));
                    child.window.decor.focused=true;
                    assert ShelfRocker.focused();
                    owner.ending=true;assert !ShelfRocker.focused() && !child.send(25);owner.ending=false;
                    owner.gone=true;assert !ShelfRocker.focused() && !child.send(25);owner.gone=false;
                    child.shown=false;assert !ShelfRocker.focused() && !child.send(25);
                    assert VolumeMeter.adjusted==before+3;
                }
                parent.window.decor.focused=true;
                assert ShelfRocker.focused() && parent.send(24);
                parent.shown=false;
                assert !ShelfRocker.focused();
            }
        }
        assert ConsoleDialog.buttons==8;
        // A second (unfocused) surface must not displace a focused owner.
        Dialog first=new Dialog(),second=new Dialog();
        ShelfRocker.install(owner,first);
        ShelfRocker.install(owner,second);
        first.shown=second.shown=true;
        first.window.decor.focused=true;
        assert ShelfRocker.focused() && first.send(24) && !second.send(24);
        first.shown=second.shown=false;
        assert !ShelfRocker.focused();
        Dialog fallback=new Dialog();fallback.shown=true;fallback.window.decor.focused=true;
        ShelfRocker.install(owner,fallback);
        fallback.frame=new View();assert !fallback.send(24);
        fallback.frame=new FrameLayout();OutsideVolume.theme=false;assert !fallback.send(25);
        assert !ShelfRocker.filteredVolume(new KeyEvent(25));
    }
}
"""
with tempfile.TemporaryDirectory() as d:
    path=Path(d)/'Cases.java'
    path.write_text(suite)
    subprocess.run(['javac','--release','17','-d',d,path],check=True)
    subprocess.run(['java','-ea','-cp',d,'Cases'],check=True)
print('PASS shelf, nested search and launch windows, inherited protection, A/B, one local volume owner and opt-out')


"""Replay controller presses at native confirmation boundaries."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess
src=(Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home/DialogButtons.java').read_text()
java="""
interface DialogInterface {
    interface OnKeyListener { boolean onKey(DialogInterface who,int key,KeyEvent e); }
}
class KeyEvent {
    static final int ACTION_DOWN=0,ACTION_UP=1,KEYCODE_BUTTON_A=96,KEYCODE_BUTTON_B=97;
    int action,device;
    long when;
    boolean cancel,held;
    KeyEvent(int a, int d, long t){action=a;device=d;when=t;}
    int getAction(){return action;}
    boolean isCanceled(){return cancel;}
    long getDownTime(){return when;}
    int getDeviceId(){return device;}
    int getRepeatCount(){return held?1:0;}
}
class View {
    boolean live=true,enabled=true,visible=true,pressed;
    boolean isEnabled(){return enabled;}
    boolean hasWindowFocus(){return live;}
    boolean isShown(){return visible;}
    void setPressed(boolean b){pressed=b;}
}
class Button extends View {
    int hits;
    boolean performClick(){hits++;return true;}
}
class Dialog implements DialogInterface {
    Button start=new Button(),next=new Button();
    View focused=start,decor=new View();
    boolean showing=true;
    int cancelled;
    boolean isShowing(){return showing;}
    Dialog getWindow(){return this;}
    View getDecorView(){return decor;}
    View getCurrentFocus(){return focused;}
    void cancel(){cancelled++;}
}
""" + src[src.index('final class DialogButtons'):] + """
class Test {
    public static void main(String[] args) {
        for(int k:new int[]{96,97}) for(int i=0;i<=12;i++) {
            Dialog d=new Dialog();
            DialogButtons pad=new DialogButtons();
            KeyEvent down=new KeyEvent(0,11,91),up=new KeyEvent(1,11,91);
            if(i!=1) assert pad.onKey(d,k,down);
            switch(i){
                case 2 -> up.cancel=true;
                case 3 -> up.device++;
                case 4 -> up.when++;
                case 5 -> d.showing=false;
                case 6 -> d.decor.live=false;
                case 7 -> {assert !pad.onKey(d,19,down);}
                case 8 -> {down.held=true;assert pad.onKey(d,k,down);}
                case 9 -> d.focused=d.next;
                case 10 -> d.start.enabled=false;
                case 11 -> d.start.visible=false;
                case 12 -> {pad=new DialogButtons();d=new Dialog();d.start.pressed=true;}
            }
            assert pad.onKey(d,k,up);
            assert pad.onKey(d,k,up);
            boolean correct=i==0||i==8;
            assert d.start.hits==(correct&&k==96?1:0)&&d.next.hits==0;
            assert d.cancelled==((correct||i>=9&&i<=11)&&k==97?1:0);
        }
    }
}
"""
with TemporaryDirectory() as tmp:
    path=Path(tmp)/'Test.java'
    path.write_text(java)
    subprocess.run(['javac',path],check=True)
    subprocess.run(['java','-ea','-cp',tmp,'Test'],check=True)
print('PASS 26 native dialog cases with repeats, duplicate or alien releases, focus moves and interruptions')


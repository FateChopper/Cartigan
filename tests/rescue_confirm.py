"""Compile the actual recovery confirmation path against small Android input doubles."""
import subprocess
import tempfile
from pathlib import Path

src=(Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home/RescueLibrary.java').read_text()
def section(start,end):
    pos=src.index(start)
    return src[pos:src.index(end,pos)]

guard=section('    private Confirmation confirmation;', '    private String profile')
dispatch=section('    @Override public void onWindowFocusChanged', '    private void choose(')
java="""import java.util.*;

class KeyEvent {
    static final int ACTION_DOWN=0,ACTION_UP=1;
    static final int KEYCODE_BUTTON_A=10, KEYCODE_DPAD_CENTER=11, KEYCODE_ENTER=12, KEYCODE_NUMPAD_ENTER=13;
    static final int KEYCODE_BUTTON_L1=14,KEYCODE_BUTTON_R1=15,KEYCODE_BUTTON_B=16,KEYCODE_BUTTON_X=17;
    static final int KEYCODE_F=18,KEYCODE_BUTTON_Y=19,KEYCODE_BUTTON_START=20;
    boolean ctrl;
    boolean isCtrlPressed(){return ctrl;}
    int code,action,repeat,device=2;
    boolean canceled;
    long time=10;
    KeyEvent(int key){ code=key; }
    int getKeyCode(){ return code; }
    int getAction(){ return action; }
    int getDeviceId(){ return device; }
    int getRepeatCount(){ return repeat; }
    long getDownTime(){ return time; }
    boolean isCanceled(){ return canceled; }
}
class Dialog {
    public void onWindowFocusChanged(boolean focus) {}
    public boolean dispatchKeyEvent(KeyEvent event) { return false; }
}
class ConfirmTest extends Dialog {
    void inputFocus(boolean focus) {}
    boolean directionKey(KeyEvent e) { return false; }
    static class Game {}
    static class View {
        boolean focused;
        boolean hasFocus(){ return focused; }
    }
    static class Row extends View {Game bound;}
    static class Button extends View {
        int clicks;
        void performClick(){ clicks++; }
    }
    static class Games extends View {
        final Row row = new Row();
        Game selected;
        Object getSelectedItem(){ return selected; }
        View getSelectedView(){ return row; }
    }
    final Games list=new Games();
    final Button header=new Button();
    final View search=new View();
    final Set<Integer> pressed=new HashSet<>();
    int revision, launches, searches, choices;
    void cycle(int by){ revision++; }
    int opens;
    void collections(){ opens++; }
    void openSearch(){ searches++; }
    void focusGames(){ list.focused=true; }
    void onBackPressed(){}
    View getCurrentFocus(){ return search.focused ? search : header; }
    Game game=new Game();
    void choosePlayer(Game g){ assert g==game; choices++; }
    void choose(Game g){ assert g==game; launches++; }
"""+guard+dispatch+"""
    static ConfirmTest shelf(){
        ConfirmTest lib=new ConfirmTest();
        lib.list.focused=true;
        lib.list.selected=lib.list.row.bound=lib.game;
        return lib;
    }
    public static void main(String[] args){
        for(int code:new int[]{10,11,12,13,20}){
            for(int scenario=0; scenario<=12; scenario++){
                ConfirmTest lib=shelf();
                KeyEvent e=new KeyEvent(code);
                if(scenario!=1) assert lib.dispatchKeyEvent(e);
                switch(scenario){
                    case 1: break; // unmatched release
                    case 2: lib.list.selected=lib.list.row.bound=new Game(); break;
                    case 3: lib.list.row.bound=new Game(); break;
                    case 4: lib.revision++; break;
                    case 5: e.device++; break;
                    case 6: e.time++; break;
                    case 7: e.canceled=true; break;
                    case 8: lib.onWindowFocusChanged(false); lib.onWindowFocusChanged(true); break;
                    case 9: lib.list.focused=false; break;
                    case 10: e.code=code==10?11:10; break;
                    case 11: lib.list.selected=new Game(); e.repeat=2; lib.dispatchKeyEvent(e); break;
                    case 12: lib.list.selected=null; break;
                }
                assert lib.launches==0 && lib.choices==0;
                e.action=1;
                lib.dispatchKeyEvent(e);
                lib.dispatchKeyEvent(e);
                assert lib.launches==(scenario==0 && code!=20?1:0): code+"/"+scenario;
                assert lib.choices==(scenario==0 && code==20?1:0): code+"/"+scenario;
                assert lib.header.clicks==0 && lib.searches==0;
            }
        }
        ConfirmTest lib=shelf();
        lib.list.focused=false;
        KeyEvent start=new KeyEvent(20);
        lib.dispatchKeyEvent(start);start.action=1;lib.dispatchKeyEvent(start);
        assert lib.list.focused && lib.choices==0 && lib.header.clicks==0 && lib.launches==0;
        lib.list.focused=false;
        KeyEvent a=new KeyEvent(10);
        lib.dispatchKeyEvent(a); a.action=1; lib.dispatchKeyEvent(a);
        assert lib.header.clicks==1;
        lib.search.focused=true;
        a.action=0; lib.dispatchKeyEvent(a); a.action=1; lib.dispatchKeyEvent(a);
        assert lib.searches==1;
        KeyEvent find=new KeyEvent(18);
        assert !lib.dispatchKeyEvent(find);
        find.ctrl=true;
        assert lib.dispatchKeyEvent(find);
        find.repeat=1;
        assert lib.dispatchKeyEvent(find);
        find.action=1;
        assert lib.dispatchKeyEvent(find);
        assert lib.searches==2;
        KeyEvent y=new KeyEvent(19);
        y.action=1;assert lib.dispatchKeyEvent(y) && lib.opens==0;
        y.action=0;lib.dispatchKeyEvent(y);
        y.action=1;lib.dispatchKeyEvent(y);lib.dispatchKeyEvent(y);
        assert lib.opens==1 && lib.launches==0;
        assert !lib.dispatchKeyEvent(new KeyEvent(12)); // editor owns Enter
    }
}
"""
with tempfile.TemporaryDirectory() as work:
    Path(work,'ConfirmTest.java').write_text(java)
    subprocess.run(['javac','ConfirmTest.java'],cwd=work,check=True)
    subprocess.run(['java','-ea','ConfirmTest'],cwd=work,check=True)
print('PASS recovery confirmation across five keys, interrupted gestures and editor handoff (JDK doubles)')

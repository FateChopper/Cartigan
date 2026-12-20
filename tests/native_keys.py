from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess
base=Path('app/src/main/java/dev/thor/home')
def extract(file,begin,end):
    src=(base/file).read_text()
    return src[src.index(begin):src.index(end,src.index(begin))]
main=extract('MainActivity.java','    @Override public boolean dispatchKeyEvent','    @Override public void onWindowFocusChanged')
drawer=extract('PocketActivity.java','    @Override public boolean dispatchKeyEvent','    private void focusGrid()')
movement=extract('PocketActivity.java','    private void move(int code)', '    @Override public boolean dispatchKeyEvent')
source="""
import java.util.*;
record KeyEvent(int getKeyCode,int getAction,int getRepeatCount){
    static final int KEYCODE_BUTTON_A=1,KEYCODE_BUTTON_B=2,KEYCODE_DPAD_UP=3,
       KEYCODE_DPAD_DOWN=4,KEYCODE_DPAD_LEFT=5,KEYCODE_DPAD_RIGHT=6,KEYCODE_BUTTON_X=7,KEYCODE_DPAD_CENTER=8,KEYCODE_ENTER=9,KEYCODE_NUMPAD_ENTER=10,
       KEYCODE_BUTTON_L1=11,KEYCODE_BUTTON_R1=12,ACTION_DOWN=0;
    boolean isCanceled(){return false;}
}
class ShelfRocker {
    static boolean volumeKey(int code){return code==24 || code==25 || code==164;}
}
class Base {
    int backs,systemKeys;
    public void onBackPressed(){backs++;}
    public boolean dispatchKeyEvent(KeyEvent e){systemKeys++;return false;}
    public boolean dispatchGenericMotionEvent(MotionEvent e){return false;}
    void press(int key){dispatchKeyEvent(new KeyEvent(key,0,0));dispatchKeyEvent(new KeyEvent(key,0,1));dispatchKeyEvent(new KeyEvent(key,1,0));}
}
class MotionEvent{}
class Intent{
    static final int CATEGORY_HOME=5;boolean home;
    boolean hasCategory(int category){assert category==5;return home;}
}
class Test extends Base{
    Test pad=this,hardware=this,entrance=this,desk;
    int deskBack, deskStick;
    void back(){deskBack++;}
    boolean stick(MotionEvent event){deskStick++;return true;}
    boolean acceptVolume;
    boolean filteredVolume(KeyEvent event){assert ShelfRocker.volumeKey(event.getKeyCode());return acceptVolume;}
    void controllerInput(String key){emit("input",key);}
    boolean rendererLost,cancel,available=true;
    int focuses,clicks,hardwareCount;
    Intent i=new Intent();
    Intent getIntent(){return i;}
    boolean key(KeyEvent e){hardwareCount++;return true;}
    boolean motion(MotionEvent e){return true;}
    boolean canOpen(){return available;}
    boolean cancelTestKey(){return cancel;}
    void focusAction(){focuses++;}
    void emit(String type,String key){assert type.equals("input")&&key.equals("b");clicks++;}
""" +main+ """
    public static void main(String[] a){
        Test t=new Test();
        t.desk=t;t.press(2);t.press(1);
        assert t.backs==0 && t.focuses==0 && t.hardwareCount==0;
        t.onBackPressed();assert t.deskBack==1 && t.backs==0;
        assert t.dispatchGenericMotionEvent(new MotionEvent()) && t.deskStick==1;
        t.desk=null;
        assert t.dispatchGenericMotionEvent(new MotionEvent()) && t.deskStick==2;
        t.available=false;
        assert !t.dispatchGenericMotionEvent(new MotionEvent()) && t.deskStick==2;
        t.available=true;
        t.press(2);assert t.backs==1 && t.hardwareCount==0;
        t.i.home=true;t.press(2);assert t.backs==1;
        t.press(1);assert t.focuses==1;
        t.available=false;t.press(1);assert t.focuses==1;
        t.pad=null;t.press(1);assert t.hardwareCount==3;
        for(int code:new int[]{24,25,164}){
            int old=t.systemKeys;
            t.acceptVolume=false;t.press(code);
            assert t.systemKeys==old+3 && t.hardwareCount==3;
            t.acceptVolume=true;t.press(code);
            assert t.systemKeys==old+3 && t.hardwareCount==3;
        }
        t.onBackPressed();assert t.clicks==1;t.cancel=true;t.onBackPressed();assert t.clicks==1;
        System.out.println("Native recovery dispatch host double passed for B back, HOME guard, A focus, repeat and release, and restore to library");
        Drawer d=new Drawer();d.press(1);assert d.settings.requests==1;
        d.entries.add("app");d.press(1);assert d.focuses==1&&d.opens==0;
        d.grid.focus=true;d.grid.touch=true;d.press(1);assert d.focuses==2 && d.opens==0;
        d.grid.touch=false;d.press(1);assert d.opens==1;
        d.fresh=false;d.press(1);d.press(8);assert d.opens==1;
        d.fresh=true;d.press(8);d.press(9);d.press(10);assert d.opens==4;
        d.grid.focus=false;d.settings.focus=true;d.press(1);assert d.settings.clicks==1;
        d.press(7);assert d.searches==1;
        d.settings.focus=false;d.find.focus=true;d.press(1);assert d.find.clicks==1;
        d.press(4);assert d.focuses==3;d.find.focus=false;d.back.focus=true;d.press(1);assert d.back.clicks==1;
        d.press(2);assert d.backs==1;
        d.back.focus=false;for(int j=3;j<=6;j++)d.press(j);assert d.focuses==7;
        for(int i=1;i<14;i++)d.entries.add("app"+i);
        d.grid.focus=true;d.back.focus=false;d.grid.at=2;
        d.press(12);assert d.grid.at==8;
        d.press(12);assert d.grid.at==13;
        d.press(11);assert d.grid.at==8;
        d.catalogPending=true;d.press(11);assert d.grid.at==8;
        d.catalogPending=false;d.fresh=false;d.press(11);assert d.grid.at==8;
        System.out.println("Pocket shoulder dispatch passed, including short row, held and stale inputs");
        System.out.println("Pocket dispatch host double passed for A select, B back, Settings, held key suppression, D-pad focus and touch recovery");
    }
}
class Drawer extends Base {
    ArrayList<String> entries=new ArrayList<>();
    boolean headerUsed;
    int focuses,opens;
    long focusedAt;
    Drawer navigator=this;
    int pageFrom=-1,pageTo,tileHeight=50;
    boolean catalogPending;
    boolean navigating(){return true;}
    void reset(){}
    int selectedComponent(){return grid.at;}
    int locate(int index,int fallback){return index<entries.size()?index:fallback;}
    boolean key(KeyEvent event,long ignored){
        int code=event.getKeyCode();
        if(code<3||code>6)return false;
        if(event.getAction()==0&&event.getRepeatCount()==0)move(code);
        return true;
    }
    static class View{
        static final int LAYOUT_DIRECTION_RTL=1;
        int getLayoutDirection(){return 0;}
        int getNumColumns(){return 3;}
        int at;
        boolean isLayoutRequested(){return false;}
        int getHeight(){return 100;}
        int getVerticalSpacing(){return 0;}
        int getPaddingTop(){return 0;}
        int getPaddingBottom(){return 0;}
        void setSelection(int index){at=index;}
        boolean focus,touch;
        int requests,clicks;
        boolean hasFocus(){return focus;}void requestFocusFromTouch(){requests++;}
        void performClick(){clicks++;}boolean isInTouchMode(){return touch;}
        int getSelectedItemPosition(){return at;}
    }
    View grid=new View(),settings=new View(),back=new View(),find=new View();
    int searches;
    boolean fresh=true;
    boolean freshKey(KeyEvent e){return fresh;}
    void confirmGrid(KeyEvent e,int p){open(p);}
    void openSearch(){searches++;}
    void open(int pos){assert pos==0; opens++;}
    void finish(){backs++;}
    View getCurrentFocus(){return grid.focus?grid:settings.focus?settings:find.focus?find:back.focus?back:null;}
    void focusGrid(){focuses++;}
""" +movement+drawer+ """
}
"""
with TemporaryDirectory() as d:
    dest=Path(d)/'Test.java'
    dest.write_text(source)
    subprocess.run(['javac','--release','17',str(dest)],check=True)
    subprocess.run(['java','-ea','-cp',d,'Test'],check=True)

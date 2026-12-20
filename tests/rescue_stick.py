"""Exercise Browse games using the same clock, key and axis doubles as the drawer."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess
from stick_model import java, controller_model

shelf = (java / 'RescueLibrary.java').read_text()
controls = shelf[shelf.index('    private long focusedAt'):shelf.index('    @Override public void onWindowFocusChanged')]
assert 'if (directionKey(event)) return true;' in shelf
assert 'inputFocus(focus);' in shelf
for method in ('filter()', 'openSearch()', 'choose(Game game)', 'onStop()'):
    body = shelf.split('void ' + method + ' {', 1)[1].split('\n    }', 1)[0]
    assert 'navigator.reset();' in body, method

source = controller_model + """
class Dialog extends KeyEvent {
    public boolean dispatchGenericMotionEvent(MotionEvent event) {return false;}
    public boolean dispatchTouchEvent(MotionEvent event) {return true;}
}
class ShelfTest extends Dialog {
    class View {
        static final int LAYOUT_DIRECTION_RTL=1, FOCUS_UP=2, FOCUS_LEFT=3, FOCUS_RIGHT=4;
        int top;
        boolean hasFocus(){return focused == this;}
        boolean requestFocusFromTouch(){focused=this; inTouch=false; return true;}
        int getTop(){return top;}
        int getHeight(){return 32;}
        View focusSearch(int dir){
            if (this==search && dir==FOCUS_UP) return prev;
            if (this==prev && dir==FOCUS_RIGHT) return next;
            if (this==next && dir==FOCUS_LEFT) return prev;
            return null;
        }
    }
    class Button extends View {}
    class ListView extends View {
        int pos, offset;
        boolean hasWindowFocus(){return window;}
        boolean isInTouchMode(){return inTouch;}
        int getLayoutDirection(){return rtl?1:0;}
        int getSelectedItemPosition(){return pos;}
        int getFirstVisiblePosition(){return 0;}
        int getLastVisiblePosition(){return 4;}
        int getHeight(){return 150;}
        int getPaddingTop(){return 2;}
        int getPaddingBottom(){return 4;}
        View getChildAt(int index){
            if(index<0 || index>4) return null;
            View row = new View(); row.top=32*index+2; return row;
        }
        View getSelectedView(){return getChildAt(pos);}
        void setSelectionFromTop(int target,int y){
            assert target>=0 && target<shown.size();
            pos=target; offset=y;
        }
    }
    class Question {boolean isShowing(){return true;}}
    boolean closed, opening, inTouch, rtl, window=true;
    Question question;
    Object editor, confirmation;
    java.util.Set<Integer> pressed=new java.util.HashSet<>();
    java.util.List<Integer> shown=new java.util.ArrayList<>(java.util.Collections.nCopies(11, 1));
    ListView list=new ListView();
    Button prev=new Button(), next=new Button();
    View search=new View(), focused=list;
    View getCurrentFocus(){return focused;}
    void focusGames(){if(!shown.isEmpty()){list.requestFocusFromTouch(); if(list.pos<0)list.pos=0;}}
""" + controls.replace('android.os.SystemClock', 'SystemClock') + """
    void tilt(int axis,float amount){
        MotionEvent e=new MotionEvent();
        e.values[axis]=amount;
        assert dispatchGenericMotionEvent(e);
    }
    void center(){tilt(0,0);SystemClock.now+=50;}
    boolean key(int code,int action){
        KeyEvent e=new KeyEvent(); e.key=code;e.action=action;
        return directionKey(e);
    }
    void touch(int action){
        MotionEvent e=new MotionEvent();e.action=action;
        assert dispatchTouchEvent(e);
    }
    void run(){
        inputFocus(true);
        confirmation=new Object();
        tilt(MotionEvent.AXIS_Y,.2f);
        assert list.pos==0 && confirmation!=null;
        tilt(MotionEvent.AXIS_Y,1);
        assert list.pos==1 && list.offset==32 && confirmation==null;
        Handler.tick(330); Handler.tick(116);
        assert list.pos==3 && list.offset==96;
        Handler.tick(116);assert list.pos==4 && list.offset==112;
        center();assert Handler.work==null;
        tilt(MotionEvent.AXIS_Z,1); assert list.pos==8 && list.offset==112;
        center();tilt(MotionEvent.AXIS_X,1);assert list.pos==10;
        Handler.tick(330);assert list.pos==10;
        center();rtl=true;tilt(MotionEvent.AXIS_Z,1);assert list.pos==6;
        center();rtl=false;tilt(MotionEvent.AXIS_RZ,-1);assert list.pos==5;
        center();tilt(MotionEvent.AXIS_HAT_Y,-1);
        assert key(KEYCODE_DPAD_UP,ACTION_DOWN);
        assert list.pos==4;
        assert key(KEYCODE_DPAD_UP,ACTION_UP);
        center();assert key(KEYCODE_DPAD_LEFT,ACTION_DOWN);
        assert list.pos==0;key(KEYCODE_DPAD_LEFT,ACTION_UP);
        tilt(MotionEvent.AXIS_Y,-1);assert focused==search;
        center();assert !key(KEYCODE_DPAD_LEFT,ACTION_DOWN);
        tilt(MotionEvent.AXIS_RZ,-1);assert focused==prev;
        center();tilt(MotionEvent.AXIS_X,1);assert focused==next;
        center();tilt(MotionEvent.AXIS_Y,1);assert focused==search;
        Handler.tick(330);assert focused==list;
        Handler.tick(116);assert list.pos==1;
        inputFocus(false);assert Handler.work==null;
        inputFocus(true);tilt(MotionEvent.AXIS_Y,1);assert list.pos==1;
        center();tilt(MotionEvent.AXIS_Y,1);assert list.pos==2;
        confirmation=new Object();pressed.add(1);
        touch(MotionEvent.ACTION_DOWN);
        assert Handler.work==null && confirmation==null && pressed.isEmpty();
        tilt(MotionEvent.AXIS_Y,1);
        touch(MotionEvent.ACTION_UP);
        tilt(MotionEvent.AXIS_Y,1);assert list.pos==2;
        center();inTouch=true;list.pos=-1;
        tilt(MotionEvent.AXIS_Y,1);assert list.pos==0 && !inTouch;
        center();question=new Question();tilt(MotionEvent.AXIS_Y,1);assert list.pos==0;
        center();question=null;editor=new Object();tilt(MotionEvent.AXIS_Y,1);assert list.pos==0;
        center();editor=null;opening=true;tilt(MotionEvent.AXIS_Y,1);assert list.pos==0;
        center();opening=false;shown.clear();tilt(MotionEvent.AXIS_Y,1);assert focused==search;
        center();closed=true;tilt(MotionEvent.AXIS_Y,-1);
        assert focused==search && Handler.work==null;
        MotionEvent mouse=new MotionEvent();mouse.joystick=false;
        assert !dispatchGenericMotionEvent(mouse);
    }
    public static void main(String[] args){
        new ShelfTest().run();
        System.out.println("PASS Browse games stick, D-pad, hat, paging, row alignment, focus, touch, interruptions and empty results");
    }
}
"""
with TemporaryDirectory() as tmp:
    path = Path(tmp) / 'ShelfTest.java'
    path.write_text(source)
    subprocess.run(['javac','--release','17',path],check=True)
    subprocess.run(['java','-ea','-cp',tmp,'ShelfTest'],check=True)

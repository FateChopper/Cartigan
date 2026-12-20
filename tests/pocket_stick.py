"""Real motion, key handling and layout decisions against a deterministic main loop."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess
from stick_model import java, controller_model

pocket=(java/'PocketActivity.java').read_text()
assert pocket.count('navigator.reset();')>=4
move=pocket[pocket.index('    private void move(int code)'):pocket.index('    @Override public boolean dispatchKeyEvent')]
source=controller_model+"""
class Test extends KeyEvent {
    int pageFrom;
    boolean active=true, headerUsed,rtl;
    class View {
        static final int LAYOUT_DIRECTION_RTL=1;
        int pos;
        int getLayoutDirection(){return rtl?1:0;}
        int getSelectedItemPosition(){return pos;}
        void setSelection(int n){assert n>=0 && n<entries.size(); pos=n;}
        int getNumColumns(){return 4;}
        boolean isInTouchMode(){return false;}
        boolean hasFocus(){return focused==this;}
        void requestFocusFromTouch(){focused=this;}
    }
    View grid=new View(),settings=new View(),find=new View(),back=new View(),focused=grid;
    java.util.List<Integer> entries=new java.util.ArrayList<>(java.util.Collections.nCopies(11,1));
    View getCurrentFocus(){return focused;}
    void focusGrid(){focused=grid;}
""" + move + """
    int calls;
    PocketNavigator nav=new PocketNavigator(()->active,d->{calls++;move(d);});
    void motion(float x,float y,float z,float rz,float hx,float hy){
        MotionEvent e=new MotionEvent();
        e.values=new float[]{x,y,z,rz,hx,hy};
        assert nav.motion(e,0);
    }
    void stick(float x,float y){motion(x,y,0,0,0,0);}
    void hat(float x,float y){motion(0,0,0,0,x,y);}
    void key(int d,int action,int count){
        KeyEvent e=new KeyEvent();
        e.key=d;e.action=action;e.repeats=count;
        assert nav.key(e,0);
    }
    void exercise(){
        stick(.61f,0);assert calls==0;
        stick(.7f,0);stick(.5f,0);stick(.8f,.85f);assert calls==1&&grid.pos==1;
        Handler.tick(330);Handler.tick(116);assert grid.pos==3;
        stick(.7f,.99f);assert grid.pos==7;
        stick(0,0);assert Handler.work==null;
        motion(0,0,0,1,0,0);assert grid.pos==10;
        Handler.tick(330);assert grid.pos==10;
        motion(0,0,-1,0,0,0);assert grid.pos==9;
        motion(0,0,.41f,0,0,0);assert Handler.work==null;
        stick(0,-1);assert grid.pos==5;
        Handler.tick(330);assert grid.pos==1;
        Handler.tick(116);assert focused==find;
        Handler.tick(116);assert focused==settings;
        stick(1,0);assert focused==back;
        stick(0,1);assert focused==find;
        Handler.tick(330);assert focused==grid&&grid.pos==1;
        stick(0,0);
        // One physical press may arrive in either order. Digital repeats own it after key down.
        hat(1,0);key(4,0,0);assert grid.pos==2&&Handler.work==null;
        key(4,0,1);assert grid.pos==3;
        key(4,1,0);hat(1,0);int n=calls;
        SystemClock.now+=500;hat(1,0);assert calls==n;
        hat(0,0);
        key(3,0,0);hat(-1,0);key(3,1,0);assert grid.pos==2&&Handler.work==null;
        hat(0,0);SystemClock.now+=50;
        hat(-1,0);hat(0,0);key(3,0,0);key(3,1,0);assert grid.pos==1;
        // Fast independent presses from a single source must survive the duplicate window.
        key(3,0,0);key(3,1,0);assert grid.pos==0;
        hat(1,0);hat(0,0);hat(1,0);assert grid.pos==2;hat(0,0);
        nav.reset();
        stick(0,1);assert grid.pos==6;
        nav.reset();assert Handler.work==null;
        stick(0,1);assert grid.pos==6;
        stick(0,0);stick(0,1);assert grid.pos==10;
        active=false;Handler.tick(330);assert Handler.work==null;
        active=true;stick(0,0);
        MotionEvent m=new MotionEvent();m.joystick=false;assert !nav.motion(m,0);
        m.joystick=true;m.values[0]=-1;m.time-=500;
        assert nav.motion(m,0)&&Handler.work==null&&grid.pos==10;
        stick(0,0);stick(Float.NaN,1);assert Handler.work==null;
        stick(-1,0);assert grid.pos==9;
        InputDevice.connected=false;Handler.tick(330);assert Handler.work==null;
        InputDevice.connected=true;stick(0,0);
        rtl=true;stick(1,0);assert grid.pos==8;
        m.action=MotionEvent.ACTION_CANCEL;
        assert nav.motion(m,0)&&Handler.work==null;
        key(2,0,0);hat(0,1);nav.reset();
        int stopped=calls;
        hat(0,1);key(2,0,1);key(2,1,0);
        assert calls==stopped&&Handler.work==null;
        hat(0,0);hat(0,1);assert calls==stopped+1;
        hat(0,0);
        entries.clear();focused=null;stick(0,-1);assert focused==settings&&headerUsed;
        stick(0,0);assert !nav.key(new KeyEvent(),0);
    }
    public static void main(String[] args){
        new Test().exercise();
        System.out.println("PASS both sticks, hat/key echoes, D-pad repeat, focus, drift, disconnect, RTL, partial rows and empty drawer");
    }
}
"""
with TemporaryDirectory() as tmp:
    path=Path(tmp)/'Test.java'
    path.write_text(source)
    subprocess.run(['javac','--release','17',path],check=True)
    subprocess.run(['java','-ea','-cp',tmp,'Test'],check=True)


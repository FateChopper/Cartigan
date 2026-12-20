from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess
src=Path('app/src/main/java/dev/thor/home/MainActivity.java').read_text()
def extract(start,end):
    a=src.index(start)
    return src[a:src.index(end,a)]
case="""
class Test extends Parent {
    boolean running=true,retryRequested,homeChooserOpen,focus=true;
    Object last,web;
    int recreates;
    Object getLastNonConfigurationInstance(){return last;}
    boolean hasWindowFocus(){return focus;}
    boolean isDestroyed(){return false;}
    boolean isFinishing(){return false;}
    void recreate(){recreates++;last=onRetainNonConfigurationInstance();}
    record KeyEvent(int getAction,int getRepeatCount,boolean isCanceled){
        static final int KEYCODE_BUTTON_A=96, ACTION_DOWN=0,ACTION_UP=1;
    }
    class View{
        boolean pressed;
        boolean isPressed(){return pressed;}
        void setPressed(boolean p){pressed=p;}
        void performClick(){retryLauncher();}
    }
""" + extract('private boolean manualStartup;', 'private final Runnable beginWeb=')+ extract('private void retryLauncher()', 'private void showRecovery()') +extract('private boolean recoveryKey(', 'private WebViewClient localClient()') + """
    void check(int flags){
        View b=new View();
        focus=(flags&1)==0;
        homeChooserOpen=(flags&2)!=0;
        running=(flags&4)==0;
        if((flags&8)!=0)web=this;
        boolean canceled=(flags&16)!=0;
        boolean fresh=(flags&32)==0;
        if(fresh)assert recoveryKey(b,96,new KeyEvent(0,0,false));
        for(int i=1;i<4;i++)assert recoveryKey(b,96,new KeyEvent(0,i,false));
        assert recreates==0;
        for(int i=0;i<3;i++)assert recoveryKey(b,96,new KeyEvent(1,0,canceled));
        assert recreates==(flags==0?1:0);
        captureRetry();last=null;
        assert manualStartup==(flags==0);
    }
    public static void main(String[] args){
        for(int n=0;n<64;n++)new Test().check(n);
        System.out.println("PASS 64 host A-button retry cases including priority of chooser, canceled or orphan releases, focus, held and repeated events, and retained single request");
    }
}
class Parent {public Object onRetainNonConfigurationInstance(){return null;}}
"""
with TemporaryDirectory() as d:
    p=Path(d)/'Test.java'
    p.write_text(case)
    subprocess.run(['java','-ea',str(p)],check=True)

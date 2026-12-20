"""Exercise the real upper AYN route on the host, without a WebView or second-screen API."""
from pathlib import Path
import re
import subprocess
import tempfile

java = Path(__file__).resolve().parents[1] / 'app/src/main/java/dev/thor/home'
activity = (java / 'MainActivity.java').read_text()
panel = (java / 'AynPanel.java').read_text()


def method(source, signature):
    start = source.index('    ' + signature)
    return source[start:source.index('\n    }', start) + 6]


# Run the actual pre-draw guard as well. A launcher moved to another display
# can retain focus, the same activity and the original paired state.
guard = re.search(
    r'shell\.getViewTreeObserver\(\)\.addOnPreDrawListener\(\(\)->\{(.*?)\n        \}\);',
    activity, re.S)
assert guard, 'check display ownership again before drawing the upper panel'
assert 'this::controllerInput' in activity
assert 'if(!focus)closeAynPanel()' in activity.replace(' ', '')
assert 'closeAynPanel();' in method(activity, '@Override protected void onPause()')

program = """
class Display {
    static final int DEFAULT_DISPLAY=0, STATE_ON=2, FLAG_PRIVATE=4, FLAG_PRESENTATION=8;
    int id, flags, state=STATE_ON;
    boolean valid=true;
    record Mode(int getPhysicalWidth, int getPhysicalHeight) {}
    Mode mode=new Mode(1920,1080);
    int getDisplayId(){return id;}
    Mode getMode(){return mode;}
    boolean isValid(){return valid;}
    int getState(){return state;}
    int getFlags(){return flags;}
}
class View {
    static final int VISIBLE=0, INVISIBLE=4;
    int visibility=VISIBLE;
    int getVisibility(){return visibility;}
}
class KeyguardManager {
    boolean locked;
    boolean isKeyguardLocked(){return locked;}
}
class AynPanel {
    final Runnable close;
    int index;
    final Button[] keys={new Button(),new Button(),new Button()};
    class Button {
        void performClick(){close.run();}
        void setSelected(boolean selected){}
    }
    AynPanel(MainActivity owner,boolean dark,boolean motion,Runnable close){
        this.close=close;
    }
""" + method(panel, 'void input(String key)') + method(panel, 'private void move(int step)') + """
}
class MainActivity {
    boolean running=true, ready=true, focus=true, attached=true;
    boolean dispatching, rendererLost, homeChooserOpen, quickOpen, quickDraining;
    boolean ending, destroyed, playing, aynNight, aynMotion;
    Display display=new Display();
    KeyguardManager lock=new KeyguardManager();
    MainActivity primary=this, shell=this, media=this, hardware=this;
    // These cannot be moved or drawn by the code under test.
    final View web=new View(), stage=new View();
    Object pad, desk;
    AynPanel aynPanel, attachedPanel;
    int added, removed, stopped;
    String lastInput;
    Display getDisplay(){return display;}
    boolean isAttachedToWindow(){return attached;}
    boolean hasWindowFocus(){return focus;}
    boolean isFinishing(){return ending;}
    boolean isDestroyed(){return destroyed;}
    boolean active(){return playing;}
    KeyguardManager getSystemService(Class<KeyguardManager> type){return lock;}
    void stopDirection(){stopped++;}
    void addView(AynPanel child,int w,int h){
        assert attachedPanel==null && child==aynPanel && w==-1 && h==-1;
        attachedPanel=child;
        added++;
    }
    void removeView(AynPanel child){
        assert child!=null && child==attachedPanel;
        attachedPanel=null;
        removed++;
    }
    void emit(String name,String value){
        if (!"input".equals(name) || aynPanel!=null)
            throw new AssertionError("unexpected library event "+name+" "+value);
        lastInput=value;
    }
    boolean draw(){
""" + guard.group(1) + """
    }
""" + '\n'.join(method(activity, signature) for signature in (
    'private boolean quickHost()', 'private boolean hasUpperWindow()', 'private boolean ownsAynPanel()',
    'private void toggleAynPanel()', 'private void closeAynPanel()',
    'private void controllerInput(String key)',
)) + """
    void rejected(){
        assert !ownsAynPanel();
        int before=added;
        toggleAynPanel();
        controllerInput("quick");
        assert added==before && attachedPanel==null && aynPanel==null;
    }
    void run(){
        controllerInput("quick");
        assert draw() && added==1 && stopped==1 && attachedPanel!=null;
        controllerInput("right");
        assert aynPanel.index==1;
        controllerInput("swap");
        controllerInput("b");
        assert stopped==2 && removed==1 && attachedPanel==null && aynPanel==null;
        closeAynPanel();
        assert removed==1;
        toggleAynPanel();
        toggleAynPanel();
        assert added==2 && removed==2;
        controllerInput("quick");
        controllerInput("quick");
        assert added==3 && removed==3;

        // Transfer the activity itself to the lower panel with no focus loss.
        toggleAynPanel();
        display.id=7;
        display.flags=Display.FLAG_PRESENTATION;
        display.mode=new Display.Mode(1240,1080);
        assert draw() && removed==4;
        rejected();
        display.mode=new Display.Mode(1080,1240);
        rejected();
        display.id=Display.DEFAULT_DISPLAY;
        rejected();
        display=new Display();
        display.valid=false;rejected();display.valid=true;
        display.state=1;rejected();display.state=Display.STATE_ON;
        display=null;rejected();display=new Display();
        attached=false;rejected();attached=true;
        focus=false;rejected();focus=true;
        dispatching=true;rejected();dispatching=false;
        playing=true;rejected();playing=false;
        lock.locked=true;rejected();lock=null;rejected();lock=new KeyguardManager();
        ready=false;rejected();ready=true;
        running=false;rejected();running=true;
        ending=true;rejected();ending=false;
        destroyed=true;rejected();destroyed=false;
        homeChooserOpen=true;rejected();homeChooserOpen=false;
        rendererLost=true;rejected();rendererLost=false;
        quickOpen=true;rejected();quickOpen=false;
        quickDraining=true;rejected();quickDraining=false;
        pad=this;rejected();pad=null;
        desk=this;rejected();desk=null;

        // A queued controller event on a newly locked window must be consumed.
        toggleAynPanel();
        lock.locked=true;
        controllerInput("a");
        assert removed==5 && attachedPanel==null;
        lock.locked=false;
        toggleAynPanel();
        focus=false;
        assert draw() && removed==6;
        focus=true;
        assert lastInput==null && stopped==2*added;
        // quickReady precedes the compositor callback on a dual display.
        quickOpen=true;
        web.visibility=View.INVISIBLE;
        controllerInput("down");
        assert "down".equals(lastInput);
        controllerInput("a");controllerInput("start");controllerInput("swap");
        assert "down".equals(lastInput) : "unseen Quick action";
        controllerInput("b");
        assert "b".equals(lastInput) : "cannot cancel an opening panel";
        web.visibility=View.VISIBLE;
        controllerInput("a");
        assert "a".equals(lastInput);
        quickOpen=false;quickDraining=true;
        controllerInput("start");controllerInput("b");
        assert "a".equals(lastInput) : "hidden Home reacted while closing Quick";
        quickDraining=false;
        controllerInput("ordinary");
        assert lastInput.equals("ordinary");
    }
    public static void main(String[] args){new MainActivity().run();}
}
"""

with tempfile.TemporaryDirectory() as temp:
    main = Path(temp) / 'MainActivity.java'
    main.write_text(program)
    subprocess.run(['javac', '--release', '17', '-d', temp, main], check=True)
    subprocess.run(['java', '-ea', '-cp', temp, 'MainActivity'], check=True)
print('PASS AYN upper panel, lower rejection, display moves, power, focus, lock, gameplay and input isolation')

"""Exercise the production IME on a JDK with synthetic editor, display and window doubles."""
from pathlib import Path
import subprocess
import tempfile
import xml.etree.ElementTree as ET

root = Path(__file__).resolve().parents[1] / 'app/src/main'
a = '{http://schemas.android.com/apk/res/android}'
service, = [s for s in ET.parse(root/'AndroidManifest.xml').iter('service')
            if s.get(a+'name') == 'dev.thor.home.CartiganIme']
assert service.get(a+'permission') == 'android.permission.BIND_INPUT_METHOD'
assert service.find('intent-filter/action').get(a+'name') == 'android.view.InputMethod'
assert service.find('meta-data').get(a+'resource') == '@xml/cartigan_ime'
assert ET.parse(root/'res/xml/cartigan_ime.xml').getroot().tag == 'input-method'
source = (root/'java/dev/thor/home/CartiganIme.java').read_text()
for banned in ('getTextBeforeCursor', 'getTextAfterCursor', 'getExtractedText', 'getSelectedText',
               'getSurroundingText', 'getInitial', 'getText()', 'Clipboard', 'Log.', 'System.out',
               'SharedPreferences.Editor', '.edit()', 'WebView', 'HttpURLConnection', 'TYPE_APPLICATION_OVERLAY'):
    assert banned not in source, banned
body = source[source.index('public final class CartiganIme'):].replace('android.content.Context', 'Context')
stubs = """
import java.lang.ref.WeakReference;
import java.util.Locale;
import java.util.function.Consumer;

class Context { <T> T getSystemService(Class<T> type){return null;} }
class Build {
    static String MANUFACTURER="AYN", BRAND="Ayn", MODEL="Thor", DEVICE="", PRODUCT="";
    static class VERSION { static int SDK_INT=33; }
}
record DeviceProductInfo(int getConnectionToSinkType) {
    static final int CONNECTION_TO_SINK_BUILT_IN=1, CONNECTION_TO_SINK_UNKNOWN=0;
}
class Process {static int myUid(){return 25;}}
class SharedPreferences {
    boolean lower=true;
    boolean getBoolean(String key, boolean fallback){return "lower".equals(key) ? lower : fallback;}
    int getInt(String key, int fallback){return fallback;}
}
class View {
    static final int NO_ID=-1;
    int id=NO_ID;
    boolean focus=true;
    Display display;
    static int generateViewId(){return 42;}
    int getId(){return id;}void setId(int id){this.id=id;}
    Display getDisplay(){return display;}
    boolean hasFocus(){return focus;}
    boolean hasWindowFocus(){return focus;}
    boolean isAttachedToWindow(){return true;}
    boolean isShown(){return true;}
}
class ImeInsets { static void install(FrameLayout root){assert root!=null;} }
class DisplayPace { static void prefer(Window window){assert window!=null;} }
class FrameLayout extends View {
    Runnable pending, attached;
    void post(Runnable callback){attached=callback;}
    void postDelayed(Runnable callback, int ms){pending=callback;}
    KeyDeck child;
    FrameLayout(Context c){}
    void setMinimumHeight(int h){}
    void addView(KeyDeck child,int w,int h){assert this.child==null;this.child=child;}
    void removeAllViews(){child=null;}
}
class KeyDeck {
    static KeyDeck latest;
    final Consumer<String> send;
    boolean visible=true;
    boolean isShown(){return visible;}
    int getWidth(){return 1240;}
    int getHeight(){return 1080;}
    boolean numeric,previous,next;
    String label;
    void editor(String text,boolean prev,boolean next){label=text;previous=prev;this.next=next;}
    KeyDeck(Context context,int accent,boolean dark,int theme,Consumer<String> send){
        this.send=send;
        latest=this;
    }
    String marks;
    void reset(boolean numeric){this.numeric=numeric;}
    void reset(String extras){marks=extras;numeric=extras!=null;}
    boolean handle(KeyEvent event){return true;}
    void tap(String key){send.accept(key);}
}
class Display {
    static final int FLAG_PRIVATE=1, FLAG_SECURE=2, STATE_ON=2, DEFAULT_DISPLAY=0;
    int id,flags=FLAG_SECURE,state=STATE_ON;
    record Mode(int getPhysicalWidth,int getPhysicalHeight){}
    Mode mode;
    Display(int id,int w,int h){this.id=id;mode=new Mode(w,h);}
    Mode getMode(){return mode;}
    int getDisplayId(){return id;}
    DeviceProductInfo product;
    boolean denied;
    DeviceProductInfo getDeviceProductInfo(){
        if(denied)throw new SecurityException();
        return product;
    }
    boolean isValid(){return true;}
    int getState(){return state;}
    int getFlags(){return flags;}
}
class DisplayManager {
    interface DisplayListener {
        void onDisplayAdded(int id);
        void onDisplayChanged(int id);
        void onDisplayRemoved(int id);
    }
    boolean listening,denied;
    Display[] paired={new Display(0,1920,1080),new Display(1,1240,1080)}, current=paired;
    Display[] getDisplays(){if(denied)throw new SecurityException();return current;}
    void registerDisplayListener(DisplayListener l,Object h){listening=true;}
    void unregisterDisplayListener(DisplayListener l){listening=false;if(denied)throw new SecurityException();}
}
class WindowManager {static class LayoutParams {static int FLAG_SECURE=1,FLAG_NOT_FOCUSABLE=2;}}
class Window {
    View decor=new View();
    View getDecorView(){return decor;}
    int flags;
    void addFlags(int f){flags|=f;}
    Window getWindow(){return this;}
}
class Presentation {
    static boolean rejected,detached;
    final Window window=new Window();
    Consumer<Object> dismiss;
    static int displayId;
    Presentation(Context c,Display d){displayId=d.id;}
    Window getWindow(){return window;}
    void setCancelable(boolean value){}
    Context getContext(){return new Context();}
    void setContentView(KeyDeck keys){}
    void setOnDismissListener(Consumer<Object> cb){dismiss=cb;}
    boolean isShowing(){return true;}
    void show(){assert window.flags==3;if(rejected)throw new IllegalStateException();}
    void dismiss(){if(detached)throw new IllegalArgumentException();dismiss.accept(this);}
}
class InputBinding {int uid=25;int getUid(){return uid;}}
class EditorInfo {
    int inputType=1,fieldId=42,imeOptions,actionId;
    String actionLabel,packageName="test";
}
class KeyEvent {static final int KEYCODE_DEL=67, KEYCODE_DPAD_LEFT=21, KEYCODE_DPAD_RIGHT=22, KEYCODE_ENTER=66;}
class InputConnection {
    int commits,action;
    boolean accepts=true;
    String last;
    boolean performEditorAction(int value){action=value;return accepts;}
    boolean commitText(String input,int cursor){assert cursor==1;last=input;commits++;return true;}
}
class InputMethodManager {int switches;void showInputMethodPicker(){switches++;}}
class InputMethodService extends Context {
    static final int MODE_PRIVATE=0, TYPE_MASK_CLASS=15, TYPE_MASK_VARIATION=4080, TYPE_NULL=0,
        TYPE_CLASS_TEXT=1, TYPE_CLASS_NUMBER=2, TYPE_CLASS_PHONE=3, TYPE_CLASS_DATETIME=4,
        TYPE_NUMBER_VARIATION_PASSWORD=16, TYPE_NUMBER_FLAG_SIGNED=4096, TYPE_NUMBER_FLAG_DECIMAL=8192,
        TYPE_TEXT_FLAG_MULTI_LINE=0x20000, IME_FLAG_NO_ENTER_ACTION=0x40000000, IME_MASK_ACTION=255,
        IME_ACTION_NONE=1, IME_ACTION_UNSPECIFIED=0, IME_ACTION_GO=2, IME_ACTION_SEARCH=3,
        IME_ACTION_SEND=4, IME_ACTION_NEXT=5, IME_ACTION_DONE=6, IME_ACTION_PREVIOUS=7,
        IME_FLAG_NAVIGATE_PREVIOUS=0x04000000, IME_FLAG_NAVIGATE_NEXT=0x08000000;
    boolean started=true, shown=true;
    int sent,hidden;
    EditorInfo info=new EditorInfo();
    InputBinding binding=new InputBinding();
    InputConnection connection=new InputConnection();
    Window window=new Window();
    DisplayManager displays=new DisplayManager();
    InputMethodManager picker=new InputMethodManager();
    SharedPreferences prefs=new SharedPreferences();
    Window getWindow(){return window;}
    String getPackageName(){return "test";}
    SharedPreferences getSharedPreferences(String key,int mode){assert key.equals("cartigan_keyboard");return prefs;}
    <T> T getSystemService(Class<T> type){return type.cast(type==DisplayManager.class ? displays : picker);}
    EditorInfo getCurrentInputEditorInfo(){return info;}
    InputBinding getCurrentInputBinding(){return binding;}
    InputConnection getCurrentInputConnection(){return connection;}
    boolean isInputViewShown(){return shown;}
    boolean getCurrentInputStarted(){return started;}
    void sendDownUpKeyEvents(int code){sent=code;}
    void requestHideSelf(int flags){hidden++;}
    static final int IME_FLAG_NO_PERSONALIZED_LEARNING=0x1000000, TYPE_TEXT_VARIATION_WEB_EDIT_TEXT=160,
        TYPE_TEXT_VARIATION_SHORT_MESSAGE=64, TYPE_TEXT_VARIATION_LONG_MESSAGE=80, TYPE_TEXT_VARIATION_FILTER=176;
    boolean onEvaluateInputViewShown(){return false;}
    boolean onShowInputRequested(int flags,boolean change){return false;}
    void onWindowShown(){}
    boolean onEvaluateFullscreenMode(){return true;}
    View onCreateInputView(){return null;}
    void onStartInput(EditorInfo info,boolean restart){}
    void onStartInputView(EditorInfo info,boolean restart){}
    void onFinishInputView(boolean finishing){}
    void onWindowHidden(){}
    void onFinishInput(){}
    void onUnbindInput(){}
    void onDestroy(){}
    boolean onKeyDown(int code,KeyEvent e){return false;}
    boolean onKeyUp(int code,KeyEvent e){return false;}
}
"""
test = """
class Test {
    final CartiganIme ime = new CartiganIme();
    final FrameLayout root = (FrameLayout)ime.onCreateInputView();
    final EditorInfo info = ime.info;
    final InputConnection out = ime.connection;
    final DisplayManager dm = ime.displays;
    KeyDeck start(boolean paired) {
        ime.onStartInput(info,true);
        ime.onStartInputView(info,true);
        assert (root.child==null)==paired && dm.listening==paired;
        return KeyDeck.latest;
    }
    void recovery() {
        // On a display handoff Android can replace a connection without a
        // matching view callback, even if restarting is false.
        KeyDeck old=start(false);
        ime.onStartInput(info,false);
        assert root.attached!=null : "existing input view left empty";
        root.attached.run();
        assert root.child!=null && root.child!=old;
        old.tap("x");assert out.commits==0;
        // The root's first posted frame can precede the connection and visibility.
        ime.shown=false;
        ime.connection=null;
        ime.onStartInput(info,true);
        root.attached.run();
        assert root.child==null && root.pending!=null;
        ime.shown=true;
        root.pending.run();
        assert root.child==null;
        ime.connection=out;
        root.pending.run();
        assert root.child!=null;
        root.child.tap("g");assert out.commits==1;
        // A hidden or finished keyboard must never be reopened by a late repair.
        for(int event=0;event<4;event++) {
            ime.shown=false;
            root.pending=null;
            ime.onWindowHidden();
            ime.onWindowShown();
            root.attached.run();
            Runnable repair=root.pending;
            assert repair!=null && root.child==null;
            if(event==0)ime.onWindowHidden();
            if(event==1)ime.onFinishInputView(false);
            if(event==2)ime.onFinishInput();
            if(event==3)ime.onUnbindInput();
            ime.shown=true;
            repair.run();
            assert root.child==null;
        }
        ime.shown=false;
        ime.onWindowShown();
        root.attached.run();
        ime.shown=true;
        root.pending.run();
        assert root.child!=null;
        // A controller change should keep an existing view visible during a
        // connection handoff, but a disconnected IME must not capture a key.
        ime.connection=null;
        assert ime.onEvaluateInputViewShown() && ime.onShowInputRequested(0,true);
        assert !ime.onKeyDown(1,new KeyEvent());
        ime.onStartInput(info,false);
        drainRepairs();
        assert root.child!=null && !dm.listening : "a late editor has no keyboard";
        root.child.tap("x");assert out.commits==1;
        assert !ime.onKeyDown(1,new KeyEvent());
        ime.connection=out;
        root.child.tap("g");assert out.commits==2;
        for(int missing=0;missing<3;missing++) {
            ime.shown=missing!=0;
            ime.started=missing!=1;
            info.inputType=missing==2 ? 0 : 1;
            ime.onStartInput(info,true);
            drainRepairs();
            assert root.child==null;
        }
    }
    void drainRepairs() {
        root.pending=null;
        root.attached.run();
        int remaining=10;
        while(root.pending!=null) {
            assert --remaining>0 : "unbounded restart loop";
            Runnable retry=root.pending;
            root.pending=null;
            retry.run();
        }
    }
    void visibleRestart() {
        KeyDeck old=start(false);
        ime.connection=null;
        root.attached=root.pending=null;
        ime.onStartInput(info,true);
        assert root.child!=null : "visible local IME collapsed before the first layout";
        KeyDeck gap=root.child;
        assert gap!=old;
        gap.tap("g");assert out.commits==0;
        assert !ime.onKeyDown(1,new KeyEvent());
        // Another restart can arrive before Android exposes the new connection.
        ime.onStartInput(info,true);
        assert root.child!=null && root.child!=gap;
        InputConnection replacement=new InputConnection();
        ime.connection=replacement;
        gap.tap("b");old.tap("a");
        assert out.commits==0 && replacement.commits==0;
        root.child.tap("c");assert replacement.commits==1;
        ime.connection=null;
        ime.onWindowHidden();
        assert !ime.onShowInputRequested(0,true) && !ime.onEvaluateInputViewShown();
        assert root.child==null;
    }
    void delayedPlacement() {
        info.packageName="outside";
        ime.binding.uid=87;
        ime.window.decor.display=dm.paired[0];
        ime.connection=null;
        KeyDeck local=start(false);
        assert root.attached!=null : "no placement retry for delayed connection";
        root.attached.run();
        assert root.child==local && !dm.listening && root.pending!=null;
        ime.connection=out;
        root.pending.run(); // No second onStartInputView.
        assert root.child==null && dm.listening;
        local.tap("x");assert out.commits==0;
        KeyDeck.latest.tap("a");assert out.commits==1;

        // A connection can also return before the display attaches.
        ime.connection=null;
        ime.window.decor.display=null;
        local=start(false);
        root.attached.run();
        ime.connection=out;
        root.pending.run();
        assert root.child==local && !dm.listening;
        ime.window.decor.display=dm.paired[0];
        root.pending.run();
        assert root.child==null && dm.listening;

        // Late callbacks must respect a hide, a private editor, and opt-out.
        for(int mode=0;mode<3;mode++){
            ime.connection=null;
            local=start(false);
            root.attached.run();
            Runnable repair=root.pending;
            if(mode==0)ime.onWindowHidden();
            if(mode==1)info.imeOptions=0x1000000;
            if(mode==2)ime.prefs.lower=false;
            ime.connection=out;
            repair.run();
            assert !dm.listening && root.child==(mode==0 ? null : local);
            info.imeOptions=0;
            ime.prefs.lower=true;
        }
        ime.connection=null;
        local=start(false);
        drainRepairs();
        assert root.child==local && !dm.listening;
    }
    void disconnectedPanel() {
        info.packageName="outside";
        ime.binding.uid=87;
        ime.window.decor.display=dm.paired[0];
        KeyDeck old=start(true);
        dm.denied=Presentation.detached=true;
        ime.onDisplayChanged(1);
        assert root.child!=null && !dm.listening;
        old.tap("x");assert out.commits==0;
        root.child.tap("a");assert out.commits==1;
        start(false);
        dm.denied=Presentation.detached=false;
    }
    void lostLowerConnection() {
        info.packageName="outside";
        ime.binding.uid=87;
        ime.window.decor.display=dm.paired[0];
        KeyDeck old=start(true);
        // A rejected lower window may be reported while Android is
        // replacing the connection, with no new start-input callback.
        ime.connection=null;
        root.attached=null;
        old.visible=false;
        root.pending.run();
        assert !dm.listening && root.child==null;
        assert root.attached!=null : "failed lower presentation left the IME empty";
        root.attached.run();
        assert root.child==null;
        ime.connection=out;
        root.pending.run();
        assert root.child!=null && !dm.listening : "failed presentation was retried";
        old.tap("a");assert out.commits==0;
        root.child.tap("g");assert out.commits==1;
        // A later disconnect followed by an explicit hide must stay hidden.
        start(true);
        ime.connection=null;
        dm.paired[1].state=0;
        root.attached=root.pending=null;
        ime.onDisplayChanged(1);
        root.attached.run();
        assert root.pending!=null && root.child==null;
        ime.onWindowHidden();
        ime.connection=out;
        root.pending.run();
        assert root.child==null && !dm.listening;
    }
    void run() {
        assert CartiganIme.trustedLowerPanel(ime,dm.paired[0])==dm.paired[1];
        assert CartiganIme.trustedLowerPanel(ime,dm.paired[1])==null;
        assert CartiganIme.trustedLowerPanel(ime,null)==null;
        assert CartiganIme.trustedLowerPanel(new Context(),dm.paired[0])==null;
        assert ime.window.flags==1 && !ime.onEvaluateFullscreenMode();
        assert ime.onEvaluateInputViewShown() && ime.onShowInputRequested(0,false);
        assert ime.onShowInputRequested(0,true);
        ime.connection=null;
        assert !ime.onShowInputRequested(0,true);
        ime.connection=out;
        ime.started=false;
        assert !ime.onEvaluateInputViewShown() && !ime.onShowInputRequested(0,false);
        assert !ime.onShowInputRequested(0,true);
        ime.started=true;
        info.inputType=0;
        assert !ime.onShowInputRequested(0,false);
        assert !ime.onShowInputRequested(0,true);
        info.inputType=1;
        ime.onWindowShown();
        assert root.child!=null;
        // The editor restarts without a follow-up view callback.
        KeyDeck previous=root.child;
        ime.onStartInput(info,true);
        Runnable superseded=root.attached;
        ime.onStartInput(info,true);
        superseded.run();assert root.child==null;
        root.attached.run();
        assert root.child!=null && root.child!=previous;
        previous.tap("x");assert out.commits==0;
        // A normal start callback supersedes the queued repair.
        ime.onStartInput(info,true);
        Runnable queued=root.attached;
        ime.onStartInputView(info,true);
        KeyDeck current=root.child;
        queued.run();assert root.child==current;
        // Never reopen a deliberately hidden or finished input window.
        ime.onStartInput(info,true);
        queued=root.attached;
        ime.onWindowHidden();
        queued.run();assert root.child==null;
        KeyDeck keys=start(false);
        for(String text:new String[]{"x","7"," ","@","ξ","🙂"}) {
            keys.tap(text);
            assert out.last.equals(text);
        }
        keys.tap("@unexpected");assert out.commits==6;
        keys.tap("@delete");assert ime.sent==67;
        keys.tap("@left");assert ime.sent==21;
        keys.tap("@right");assert ime.sent==22;
        keys.tap("@enter");assert ime.sent==66;
        String[] labels={"Enter","Enter","Go","Search","Send","Next","Done","Previous"};
        for(int action=2;action<=7;action++){
            info.imeOptions=action;
            keys=start(false);
            assert keys.label.equals(labels[action]);
            assert keys.previous==(action==7) && keys.next==(action==5);
            keys.tap("@enter");assert out.action==action;
        }
        info.imeOptions=0x4c000004;
        info.inputType=0x20001;
        keys=start(false);
        assert keys.next && keys.previous && keys.label.equals("New line");
        keys.tap("@previous");assert out.action==7;
        keys.tap("@next");assert out.action==5;
        info.imeOptions=4;
        keys.tap("@previous");assert out.action==5;
        info.inputType=1;
        info.actionLabel="Custom label must stay inside editor";
        for(int id:new int[]{0,1,4,750}){
            info.actionId=id;
            keys=start(false);
            assert keys.label.equals("Action");
            keys.tap("@enter");assert out.action==id;
        }
        info.actionLabel=null;
        info.imeOptions=3;
        out.accepts=false;ime.sent=0;
        keys=start(false);
        keys.tap("@enter");assert out.action==3 && ime.sent==0;
        out.accepts=true;
        KeyDeck oldDeck=keys;
        info.imeOptions=0x0c000007;
        keys=start(false);
        oldDeck.tap("@next");assert out.action==3;
        keys.tap("@previous");assert out.action==7;
        info.inputType=0x20001;
        info.imeOptions=0x40000006;
        keys.tap("@enter");assert out.last.equals("\\n") && out.action==7;
        info.inputType=2;
        KeyDeck numeric=start(false);
        assert numeric.numeric;
        keys.tap("x");assert out.commits==7;
        numeric.tap("@switch");assert ime.picker.switches==1;
        numeric.tap("@hide");assert ime.hidden==1;
        ime.shown=false;numeric.tap("9");assert out.commits==7;
        assert !ime.onKeyDown(1,new KeyEvent());
        ime.shown=true;
        assert ime.onKeyDown(1,new KeyEvent()) && ime.onKeyUp(1,new KeyEvent());
        View search=new View();
        search.display=dm.paired[0];
        CartiganIme.registerSearch(search);
        for(int type:new int[]{0,0x81,0x91,0xe1,0x12}){info.inputType=type;start(false);}
        info.inputType=1;
        ime.binding.uid=99;start(false);ime.binding.uid=25;
        info.packageName="outside";start(false);
        ime.binding.uid=87;
        ime.window.decor.display=null;start(false);
        ime.window.decor.display=dm.paired[0];root.attached.run();assert root.child==null;
        ime.window.decor.display=dm.paired[1];start(false);
        ime.window.decor.display=dm.paired[0];
        info.imeOptions=0;
        int[] numericTypes={2,0x12,0x3012,0x1002,0x2002,0x3002,3,4,0x14,0x24};
        String[] marks={"","","","-+",".,","-+.,","+*#,","/-:.","/-:.","/-:."};
        for(int i=0;i<numericTypes.length;i++){
            info.inputType=numericTypes[i];
            assert marks[i].equals(start(false).marks);
        }
        info.inputType=1;
        assert start(true).marks==null;
        Display thor=new Display(4,1240,1080);
        dm.current=new Display[]{thor,dm.paired[0]};
        start(true);assert Presentation.displayId==4;
        info.inputType=0x81;start(false);info.inputType=1;
        Build.MODEL="handheld";Build.DEVICE="odin2thor";
        start(true);assert Presentation.displayId==4;
        Build.MODEL="Thor";Build.DEVICE="";
        thor.product=new DeviceProductInfo(2); start(false);
        thor.product=new DeviceProductInfo(3); start(false);
        thor.product=new DeviceProductInfo(0); start(true);
        thor.denied=true; start(false);thor.denied=false;
        thor.id=7;start(false);
        thor.product=new DeviceProductInfo(1);start(true);assert Presentation.displayId==7;
        Build.VERSION.SDK_INT=29;start(false);Build.VERSION.SDK_INT=33;
        dm.current=new Display[]{thor,dm.paired[1]}; start(false);
        dm.current=new Display[]{dm.paired[0],new Display(4,3840,2160)};start(false);
        dm.current=dm.paired;
        KeyDeck external=start(true);assert Presentation.displayId==1;
        root.pending.run();assert root.child==null;
        ime.shown=false;
        external.visible=false;root.pending.run();assert root.child!=null;
        root.child.tap("x");assert out.commits==7;
        ime.shown=true;
        for(int type:new int[]{0,0x81,0x91,0xe1,0x12}){info.inputType=type;start(false);}
        info.inputType=1;
        info.imeOptions=0x1000000;start(false);
        info.imeOptions=0;
        start(true);Runnable old=root.pending;
        dm.current=new Display[]{dm.paired[0],dm.paired[1],new Display(2,3840,2160)};
        ime.onDisplayAdded(2);assert root.child!=null;
        start(false);
        dm.current=dm.paired;
        start(true);old.run();assert root.child==null;
        ime.window.decor.display=dm.paired[1];ime.onDisplayChanged(0);assert root.child!=null;
        ime.binding.uid=25;info.packageName="test";
        info.fieldId=21;start(false);info.fieldId=42;
        search.focus=false;start(false);search.focus=true;
        search.display=dm.paired[1];start(false);search.display=dm.paired[0];
        Build.MODEL="tablet";start(false);Build.MODEL="Thor";
        ime.prefs.lower=false;start(false);ime.prefs.lower=true;
        dm.paired[1].flags=0;start(false);dm.paired[1].flags=3;start(false);dm.paired[1].flags=2;
        dm.current=new Display[]{dm.paired[0],dm.paired[1],new Display(2,1920,1080)};
        start(false);dm.current=dm.paired;
        Presentation.rejected=true;start(false);Presentation.rejected=false;
        KeyDeck lower=start(true);
        ime.onStartInput(info,true);
        root.attached.run();
        assert root.child==null && dm.listening && KeyDeck.latest!=lower;
        lower.tap("x");assert out.commits==7;
        lower=KeyDeck.latest;
        lower.tap("a");assert out.commits==8;
        dm.paired[1].state=0;
        ime.onDisplayChanged(1);
        assert root.child!=null && !dm.listening;
        lower.tap("b");assert out.commits==8;
        dm.paired[1].state=2;
        lower=start(true);
        search.focus=false;lower.tap("c");assert out.commits==8 && root.child!=null;
        search.focus=true;
        lower=start(true);
        ime.onFinishInputView(false);
        lower.tap("d");assert out.commits==8 && !dm.listening;
        ime.onWindowHidden();ime.onFinishInput();ime.onUnbindInput();ime.onDestroy();
        assert root.child==null;
    }
    public static void main(String[] args){
        new Test().recovery();
        new Test().visibleRestart();
        new Test().delayedPlacement();
        new Test().disconnectedPanel();
        new Test().lostLowerConnection();
        new Test().run();
    }
}
"""
with tempfile.TemporaryDirectory() as tmp:
    path = Path(tmp)/'CartiganIme.java'
    path.write_text(stubs + body + test)
    subprocess.run(['javac','--release','17',path],check=True)
    subprocess.run(['java','-ea','-cp',tmp,'Test'],check=True)
setup=(root/'java/dev/thor/home/KeyboardSetup.java').read_text()
for token in ['ACTION_HARD_KEYBOARD_SETTINGS', 'getInputMethodList()', 'return "missing"', 'showSoftInput(field, 0)']:
    assert token in setup,token
assert 'Settings.Secure.put' not in setup
print('PASS opt-in IME, IDs 1/4, built-in and external sink guards, editor actions, local placement, trusted pair, failure fallback and stale callbacks')

# Exercise the installed/enabled/selected transitions and Android 14 fallback
# with the production state() body. No developer settings or device required.
state=setup[setup.index("    String state()"):setup.index("    private void physicalKeyboard()")]
harness="""
import java.util.*;
class StateTest {
    static class CartiganIme {}
    static class Build {static class VERSION {static int SDK_INT=33;}}
    static class Settings {static class Secure {
        static String DEFAULT_INPUT_METHOD="selected", selected;
        static String getString(Object resolver,String key){return selected;}
    }}
    record ComponentName(boolean own) {
        ComponentName(StateTest host,Class<?> service){this(service==CartiganIme.class);}
        static ComponentName unflattenFromString(String id){return new ComponentName(id.equals("our"));}
    }
    record InputMethodInfo(ComponentName getComponent) {}
    static class InputMethodManager {
        List<InputMethodInfo> all = new ArrayList<>(), enabled = new ArrayList<>();
        InputMethodInfo current;
        boolean blocked;
        List<InputMethodInfo> getInputMethodList(){return all;}
        List<InputMethodInfo> getEnabledInputMethodList(){
            if(blocked)throw new SecurityException();
            return enabled;
        }
        InputMethodInfo getCurrentInputMethodInfo(){assert Build.VERSION.SDK_INT>=34;return current;}
    }
    final StateTest host=this;
    final InputMethodManager im=new InputMethodManager();
    InputMethodManager getSystemService(Class<?> service){return im;}
    Object getContentResolver(){return null;}
""" + state + """
    void run() {
        InputMethodInfo own=new InputMethodInfo(new ComponentName(true));
        InputMethodInfo other=new InputMethodInfo(new ComponentName(false));
        im.all.add(other);im.enabled.add(other);
        assert state().equals("missing");
        im.all.add(own);assert state().equals("off");
        im.enabled.add(own);assert state().equals("enabled");
        Settings.Secure.selected="our";assert state().equals("selected");
        Build.VERSION.SDK_INT=34;assert state().equals("selected");
        im.current=other;assert state().equals("enabled");
        im.current=own;assert state().equals("selected");
        im.blocked=true;assert state().equals("unknown");
    }
    public static void main(String[] args){new StateTest().run();}
}
"""
with tempfile.TemporaryDirectory() as tmp:
    path=Path(tmp)/'StateTest.java'
    path.write_text(harness)
    subprocess.run(['java','-ea','--source','17',path],check=True)
print('PASS Android IME installed, enabled and selected states with Android 13 and 14 doubles')

# The sample field can be focused while the containing dialog still lacks focus.
# Exercise the real one-shot callback, including late delivery after dismissal.
listener = setup[setup.index('        ViewTreeObserver.OnWindowFocusChangeListener firstFocus'):
                 setup.index('        dialog.setOnDismissListener')]
focus_test = """
class SampleFocus {
    static class ViewTreeObserver {
        interface OnWindowFocusChangeListener { void onWindowFocusChanged(boolean focus); }
        void removeOnWindowFocusChangeListener(OnWindowFocusChangeListener listener) {}
    }
    static class InputMethodManager {
        int requests;
        void showSoftInput(SampleFocus field,int flags){requests++;}
    }
    final SampleFocus host=this,field=this,dialog=this;
    SampleFocus test=dialog;
    final InputMethodManager ime=new InputMethodManager();
    InputMethodManager getSystemService(Class<?> service){return ime;}
    boolean isShowing(){return true;}
    boolean isAttachedToWindow(){return true;}
    boolean hasFocus(){return true;}
    boolean window;
    boolean hasWindowFocus(){return window;}
    Runnable queued;
    void post(Runnable action){queued=action;}
    ViewTreeObserver getViewTreeObserver(){return new ViewTreeObserver();}
    void run(){
""" + listener + """
        firstFocus.onWindowFocusChanged(false);
        assert queued==null;
        firstFocus.onWindowFocusChanged(true);
        queued.run();assert ime.requests==0;
        window=true;
        firstFocus.onWindowFocusChanged(true);
        test=null;
        queued.run();assert ime.requests==0;
        test=dialog;
        firstFocus.onWindowFocusChanged(true);
        queued.run();assert ime.requests==1;
        queued=null;
        firstFocus.onWindowFocusChanged(false);
        firstFocus.onWindowFocusChanged(true);
        assert queued==null && ime.requests==1;
    }
    public static void main(String[] args){new SampleFocus().run();}
}
"""
with tempfile.TemporaryDirectory() as tmp:
    path=Path(tmp)/'SampleFocus.java'
    path.write_text(focus_test)
    subprocess.run(['java','-ea','--source','17',path],check=True)
print('PASS dialog waits for window focus, ignores stale request and shows only once')


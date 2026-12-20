"""Exercise native-only keyboard interaction without a renderer, network or IME."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess

src=Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
panel=(src/'PocketSearch.java').read_text()
drawer=(src/'PocketActivity.java').read_text()
games=(src/'RescueLibrary.java').read_text()
for forbidden in ('WebView','Clipboard','Log.', 'SharedPreferences','getIntent()', 'CartiganIme'):
    assert forbidden not in panel, forbidden
for required in ('field.setShowSoftInputOnFocus(false)', 'new KeyDeck(', 'keys.handle(event)',
                 'IMPORTANT_FOR_AUTOFILL_NO', 'IMPORTANT_FOR_CONTENT_CAPTURE_NO', 'keys.reset(false)'):
    assert required in panel,required
assert 'editor.dismiss()' in games and 'editor.dismiss()' in drawer
assert 'CartiganIme::registerSearch' in games and 'CartiganIme' not in drawer
assert 'KEYCODE_BUTTON_X' in drawer and 'KEYCODE_BUTTON_X' in games
def extract(text,a,b):
    return text[text.index(a):text.index(b,text.index(a))]
methods=extract(panel,'    private void system(', '    @Override protected void onStop').replace('Editable text','StringBuilder text')
filtering=extract(drawer,'    private List<PocketApps.Entry> matching','    private void statusLine')
code="""
import java.util.*;
import java.util.function.Consumer;
""" + (Path(__file__).resolve().parents[1]/"app/src/main/java/dev/thor/home/PocketQuery.java").read_text().split("package dev.thor.home;")[1] + """
record KeyEvent(int getKeyCode,int getAction,int getDeviceId,long getDownTime,int getRepeatCount,boolean isCanceled) {
    static final int KEYCODE_BUTTON_X=99,KEYCODE_BUTTON_B=97,ACTION_DOWN=0,ACTION_UP=1;
}
class Dialog {
    public boolean dispatchKeyEvent(KeyEvent e){return false;}
    public void onBackPressed(){}
    public void onWindowFocusChanged(boolean focused){}
}
class SearchTest extends Dialog {
    record Component(String getPackageName) {}
    static class PocketApps {
        static class Entry {
            final String title,terms;
            final Component component;
            Entry(String name,String pkg){title=name;component=new Component(pkg);terms=PocketQuery.fold(title+" "+pkg);}
        }
    }
    List<PocketApps.Entry> all=List.of(new PocketApps.Entry("Lime", "green.shell"),
        new PocketApps.Entry("Sky", "loud.radio"),new PocketApps.Entry("Sky train", "travel.rail"));
    static class EditText {
        StringBuilder text=new StringBuilder();
        int a,b;
        boolean focus=true,soft;
        int getSelectionStart(){return a;}
        int getSelectionEnd(){return b;}
        StringBuilder getText(){return text;}
        void setSelection(int n){assert n>=0&&n<=text.length();a=b=n;}
        void requestFocusFromTouch(){}
        boolean hasWindowFocus(){return focus;}
        void setShowSoftInputOnFocus(boolean value){soft=value;}
        Object getWindowToken(){return this;}
        void post(Runnable r){r.run();}
    }
    static class InputMethodManager {
        boolean available;
        int shows,hides;
        boolean showSoftInput(EditText f,int flag){shows++;return available;}
        void hideSoftInputFromWindow(Object token,int flag){hides++;}
    }
    static class View {
        static final int VISIBLE=0,GONE=8;
        int visibility;
        void reset(boolean numeric){}
        boolean handle(KeyEvent e){return false;}
        void setVisibility(int state){visibility=state;}
        void setText(String s){}
    }
    EditText field=new EditText();
    View keys=new View(),change=new View();
    InputMethodManager manager=new InputMethodManager();
    SearchTest getContext(){return this;}
    InputMethodManager getSystemService(Class<?> type){return manager;}
    boolean done,androidKeys,show=true,cancelled;
    String value;
    Consumer<String> commit=s->value=s;
    Consumer<EditText> register;
    boolean isShowing(){return show;}
    void dismiss(){show=false;}
    void cancel(){cancelled=true;show=false;}
""" + methods + filtering + """
    void run(){
        for(String q:new String[]{"", " sky ", "RADIO Sky", " sky ".repeat(10000)+" train", " SKY ".repeat(10000)+" unknown"})
            assert scanMatches(new PocketQuery(q),null)==matching(q).size();
        assert matching(" SKY ".repeat(10000)+" train").size()==1;
        assert matching(" SKY ".repeat(10000)+" unknown").isEmpty();
        assert matching(" sky ").size()==2;
        assert matching("RADIO Sky").size()==1;
        assert matching("train sky").size()==1;
        assert matching("sky lime").isEmpty();
        assert matching("  sky  train   ").size()==1;
        String words=PocketQuery.fold("Café Racer (US) 3DS Δρόμος 夜空");
        assert new PocketQuery("3ds cafe racer").matches(words);
        assert new PocketQuery("ΔΡΟΜΟΣ cafe").matches(words);
        assert new PocketQuery("夜空 3ds").matches(words);
        assert new PocketQuery("café (us)").matches(words);
        assert !new PocketQuery("racer ps2").matches(words);
        assert !new PocketQuery("か").matches(PocketQuery.fold("き"));
        assert new PocketQuery("   ").empty();
        assert matching("RADIO").get(0).title.equals("Sky");
        assert matching("").size()==3 && matching("xyz").isEmpty();
        for(String s:new String[]{"x","🙂","α"," ","@"})key(s);
        assert field.text.toString().equals("x🙂α @");
        field.setSelection(3);
        key("@left");assert field.a==1;
        key("@right");assert field.a==3;
        key("@delete");assert field.text.toString().equals("xα @");
        field.a=2;field.b=0;key("z");assert field.text.toString().equals("z @");
        field.a=0;field.b=1;key("@delete");key("@delete");key("@unknown");
        assert field.text.toString().equals(" @") && manager.shows==0;
        field.focus=false;
        key("x");assert field.text.toString().equals(" @");
        field.focus=true;
        key("@switch");
        assert !androidKeys&&!field.soft&&keys.visibility==View.VISIBLE&&manager.hides==1;
        manager.available=true;key("@switch");key("x");
        assert androidKeys&&field.soft&&keys.visibility==View.GONE&&field.text.toString().equals(" @");
        // The X release that opened the dialog must not close the new keyboard.
        for(int code:new int[]{KeyEvent.KEYCODE_BUTTON_X,KeyEvent.KEYCODE_BUTTON_B}) {
            assert dispatchKeyEvent(new KeyEvent(code,1,5,1,0,false));
            assert androidKeys : "release without a matching press hid the keyboard";
            assert dispatchKeyEvent(new KeyEvent(code,0,5,2,0,false));
            assert dispatchKeyEvent(new KeyEvent(code,1,6,2,0,false));
            assert dispatchKeyEvent(new KeyEvent(code,1,5,3,0,false));
            assert androidKeys;
            assert dispatchKeyEvent(new KeyEvent(code,0,5,4,0,false));
            onWindowFocusChanged(false);onWindowFocusChanged(true);
            assert dispatchKeyEvent(new KeyEvent(code,1,5,4,0,false));
            assert androidKeys;
            assert dispatchKeyEvent(new KeyEvent(code,0,5,5,0,false));
            assert dispatchKeyEvent(new KeyEvent(code,1,5,5,0,true));
            assert androidKeys;
            assert dispatchKeyEvent(new KeyEvent(code,0,5,6,0,false));
            assert dispatchKeyEvent(new KeyEvent(code,1,5,6,0,false));
            assert !androidKeys;
            system(true);
        }
        assert !dispatchKeyEvent(new KeyEvent(29,0,5,7,0,false));
        system(false);key("@enter");key("x");
        assert done && !show && value.equals("@") && field.text.toString().equals(" @");
        SearchTest second=new SearchTest();
        second.key("z");second.key("@hide");second.key("@enter");
        assert second.cancelled&&!second.show&&second.value==null;
    }
    public static void main(String[] args){new SearchTest().run();}
}
"""
with TemporaryDirectory() as d:
    f=Path(d)/'SearchTest.java'
    f.write_text(code)
    subprocess.run(['javac','--release','17',f],check=True)
    subprocess.run(['java','-ea','-cp',d,'SearchTest'],check=True)
print('PASS offline search, Unicode edits, package filtering, cancel, late taps and explicit IME fallback')


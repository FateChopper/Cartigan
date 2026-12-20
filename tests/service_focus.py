"""Run ServiceKeys input, focus, editor actions and cleanup with synthetic events only."""
from pathlib import Path
import subprocess
import tempfile

source = (Path(__file__).resolve().parents[1] /
          "app/src/main/java/dev/thor/home/ServiceKeys.java").read_text()

def region(start, end):
    pos = source.index(start)
    return source[pos:source.index(end, pos)]

fields = region("    private View armed;", "    ServiceKeys(Activity")
style = region("    private void styleControl(", "    private void keyboard(")
events = region("    private View[] controls()", "    /** Hand-drawn")
editor = region("        edit.setOnEditorActionListener(", "        styleControl(edit, false);")

harness = """
class ServiceFocus {
    static final int A=96, CENTER=23, UP=19, DOWN=20, B=97, ESC=111;
    record KeyEvent(int getKeyCode, int getAction, int getRepeatCount,
                    int getDeviceId, long getDownTime, boolean isCanceled) {
        static final int KEYCODE_BUTTON_A=A, KEYCODE_DPAD_CENTER=CENTER,
            KEYCODE_DPAD_UP=UP, KEYCODE_DPAD_DOWN=DOWN, KEYCODE_BUTTON_B=B,
            KEYCODE_ESCAPE=ESC, ACTION_DOWN=0, ACTION_UP=1;
    }
    static class EditorInfo { static final int IME_ACTION_NEXT=5, IME_ACTION_DONE=6; }
    static class Host {
        boolean onKeyDown(int code, KeyEvent e){return false;}
        boolean dispatchKeyEvent(KeyEvent e){return false;}
        void onWindowFocusChanged(boolean focused){}
        void onStop(){}
    }
    static class Form extends Host {
        enum Goal { SESSION, PROFILE, COVERS, SCRAPE }
        Goal goal = Goal.SESSION;
        View focus;
        int cancels;
        boolean ime;
        int accent=1, tint=2, ink=3;
        int mix(int a, int b, float factor){return a;}
        int plate(int fill,int line,int radius,int stroke){return stroke;}
        int dp(int n){return n;}
        interface FocusListener { void changed(View view, boolean focus); }
        interface EditorListener { boolean action(EditText edit, int action, KeyEvent event); }
        class View {
            boolean pressed;
            int clicks;
            FocusListener listener;
            void setPressed(boolean active){pressed=active;}
            void performClick(){clicks++;}
            void setBackground(int style){}
            boolean requestFocusFromTouch(){
                if (focus==this) return true;
                if (focus!=null) focus.listener.changed(focus,false);
                focus=this;
                listener.changed(this,true);
                return true;
            }
        }
        class TextView extends View {
            void setMinHeight(int h){}
            void setPadding(int l,int t,int r,int b){}
            void setOnFocusChangeListener(FocusListener listener){this.listener=listener;}
        }
        class Button extends TextView {}
        class EditText extends TextView {
            EditorListener action;
            class Value { int clears; void clear(){clears++;} }
            Value value=new Value();
            Value getText(){return value;}
            void setOnEditorActionListener(EditorListener listener){action=listener;}
            void next(){assert action.action(this,5,null);}
            void done(){assert action.action(this,6,null);}
        }
        EditText grid=new EditText(), user=new EditText(), api=new EditText();
        Button back=new Button(), apply=new Button();
        View getCurrentFocus(){return focus;}
        void cancel(){cancels++;}
        void keyboard(boolean show){ime=show;}
        Form(){
            for(EditText edit:new EditText[]{grid,user,api}){
""" + editor + """
                styleControl(edit,false);
            }
            styleControl(back,false);
            styleControl(apply,true);
        }
""" + fields + style + events + """
        void event(int code,int action,int repeat,int device,long down,boolean cancelled){
            assert dispatchKeyEvent(new KeyEvent(code,action,repeat,device,down,cancelled));
        }
        void down(int code){event(code,0,0,4,100,false);}
        void up(int code){event(code,1,0,4,100,false);}
        void key(int code){down(code); up(code);}
        void check(){
            up(A); assert focus==null;
            key(A); assert focus==grid && ime;
            grid.next(); assert focus==user;
            user.next(); assert focus==api;
            api.done(); assert focus==apply && !ime && apply.clicks==0;
            up(A);
            down(A); assert apply.pressed; up(CENTER); up(A);
            down(A); event(A,1,0,5,100,false);
            down(A); event(A,1,0,4,101,false);
            down(A); event(A,1,0,4,100,true);
            event(A,0,1,4,100,false); up(A);
            down(A); onWindowFocusChanged(false); onWindowFocusChanged(true); up(A);
            down(A); key(UP); key(DOWN); up(A);
            assert focus==apply && apply.clicks==0 && !apply.pressed;
            down(A); event(A,0,1,4,100,false); up(A); up(A);
            assert apply.clicks==1 && !apply.pressed;
            key(CENTER); assert apply.clicks==2;
            key(UP); assert focus==api; key(CENTER); assert ime;
            key(DOWN); assert focus==apply && !ime;
            key(DOWN); assert focus==back; key(A); assert back.clicks==1;
            for(int code:new int[]{B,ESC}){
                assert onKeyDown(code,new KeyEvent(code,0,0,4,100,false));
                assert onKeyDown(code,new KeyEvent(code,0,1,4,100,false));
            }
            assert cancels==2;
            down(A); onStop(); up(A);
            assert !back.pressed && back.clicks==1;
            for (EditText field:new EditText[]{grid,user,api}) assert field.getText().clears==1;
        }
    }
    public static void main(String[] args) {
        new Form().check();
        Form art = new Form();
        art.goal = Form.Goal.COVERS;
        art.key(A); assert art.focus==art.grid && art.ime;
        art.grid.done(); assert art.focus==art.apply && !art.ime;
        art.key(UP); assert art.focus==art.grid;
        art.key(DOWN); assert art.focus==art.apply;
        Form ra = new Form();
        ra.goal = Form.Goal.PROFILE;
        ra.key(A); assert ra.focus==ra.user && ra.ime;
        ra.key(UP); assert ra.focus==ra.user;
        ra.user.next(); assert ra.focus==ra.api;
        ra.api.done(); assert ra.focus==ra.apply && !ra.ime;
    }
}
"""
with tempfile.TemporaryDirectory() as tmp:
    test = Path(tmp) / "ServiceFocus.java"
    test.write_text(harness)
    subprocess.run(["java","-ea","--source","17",test], check=True)
print("PASS paired input, IME navigation, cancellation, focus loss, repeats and private field cleanup")

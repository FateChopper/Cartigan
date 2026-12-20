"""Run the real sheet layout and gamepad methods with small JDK 17 doubles."""
from pathlib import Path
import subprocess
import tempfile

java = Path(__file__).resolve().parents[1] / "app/src/main/java/dev/thor/home"
def source(name):
    return (java / (name + ".java")).read_text()

ui = source("ConsoleDialog")
for name in ["Services", "MediaHub", "AchievementBook", "Inbox", "RescueLibrary", "LocalRoom"]:
    s = source(name)
    assert "ConsoleDialog" in s and "AlertDialog" not in s, name
assert 'ConsoleDialog.setPalette(p.optString("accent"),p.optBoolean("dark",false))' in source("MainActivity")
assert 'FLAG_SECURE' in source("Services") and 'FLAG_SECURE' in source("Inbox")
assert 'detail = secure(b.create())' in source("Inbox") and 'dialog = secure(new Dialog' in source("Inbox")
assert ".setOnCancelListener(d->libraryChanged())" in source("Services")
assert "question.focusCancel()" in source("RescueLibrary")
assert '.setNegativeButton("Cancel",null).show().focusCancel()' in source("AchievementBook")
assert 'b.setMinHeight(dp(c, 48))' in ui and 'b.setFocusable(true)' in ui
assert 'setOnCancelListener(spec.cancel)' in ui and 'setOnKeyListener(ConsoleDialog::pad)' in ui

fits = ui[ui.index("    static boolean fits("):ui.index("    private static LinearLayout.LayoutParams slot(")]
pad = ui[ui.index("    static boolean pad("):ui.index("    static final class Builder")]
controller=source("DialogButtons")
controller=controller[controller.index("final class DialogButtons"):]
harness = """
class SheetChecks {
    static class Button extends View {}
    static class ConsoleDialog extends Dialog {
        final DialogButtons controller=new DialogButtons();
    }
    static class View {
        boolean isEnabled(){return true;}
        boolean hasWindowFocus(){return true;}
        boolean isShown(){return true;}
        boolean pressed;
        int clicks;
        boolean isPressed(){return pressed;}
        void setPressed(boolean v){pressed=v;}
        void performClick(){clicks++;}
    }
    interface DialogInterface {
        void cancel();
        interface OnKeyListener{boolean onKey(DialogInterface d, int key, KeyEvent e);}
    }
    static class Dialog implements DialogInterface {
        boolean isShowing(){return true;}
        Dialog getWindow(){return this;}
        View getDecorView(){return new View();}
        View focus;
        int cancelled;
        View getCurrentFocus(){return focus;}
        public void cancel(){cancelled++;}
    }
    record KeyEvent(int getAction,int getRepeatCount,boolean isCanceled) {
        long getDownTime(){return 5;}
        int getDeviceId(){return 6;}
        static final int KEYCODE_BUTTON_A=96, KEYCODE_BUTTON_B=97, ACTION_DOWN=0, ACTION_UP=1;
    }
""" + fits + "    static " + controller + pad.replace("android.content.DialogInterface", "DialogInterface") + """
    public static void main(String[] args) {
        var normal = new String[]{"Open","Cancel","Automatic"};
        assert fits(524,8,normal,1);
        assert !fits(260,8,normal,1);
        assert !fits(524,8,normal,2);
        assert !fits(360,8,new String[]{null,"Lower screen","Remove current from shelf"},1);
        assert fits(300,8,new String[]{null,"Cancel",null},2);
        Dialog d = new ConsoleDialog();
        Button b = new Button();
        d.focus = b;
        var down = new KeyEvent(0,0,false);
        var up = new KeyEvent(1,0,false);
        var stopped = new KeyEvent(1,0,true);
        assert !pad(d,20,down);
        assert pad(d,96,up) && b.clicks==0;
        assert pad(d,96,down) && b.pressed;
        assert pad(d,96,stopped) && !b.pressed && b.clicks==0;
        assert pad(d,96,down) && pad(d,96,new KeyEvent(0,1,false));
        assert pad(d,96,up) && b.clicks==1 && !b.pressed;
        assert pad(d,96,up) && b.clicks==1;
        d.focus=new View();
        assert !pad(d,96,down);
        assert pad(d,97,down) && pad(d,97,stopped) && d.cancelled==0;
        assert pad(d,97,down) && pad(d,97,up) && d.cancelled==1;
        System.out.println("Native sheet layout, gamepad keys, secure windows and cancel guards passed.");
    }
}
"""
with tempfile.TemporaryDirectory() as tmp:
    test = Path(tmp) / "SheetChecks.java"
    test.write_text(harness)
    subprocess.run(["java","-ea","--source","17",test], check=True)

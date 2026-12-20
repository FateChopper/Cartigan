"""One-time native player choice uses a current row and the displayed installed package only."""
from pathlib import Path
import subprocess
import tempfile

src=Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
s=(src/'RescueLibrary.java').read_text()
hold=s[s.index('list.setOnItemLongClickListener'):s.index('root.addView(list,')]
assert '((Row)view).bound == shown.get(pos)' in hold and 'choosePlayer(shown.get(pos))' in hold
assert 'return true;' in hold
body=s[s.index('    private boolean currentChoice('):s.index('    private void open(Game game,')]
assert '.edit(' not in body and 'prefs.put' not in body and '.launch(' not in body
body=body.replace('android.content.pm.PackageManager','PackageManager')
java=r"""
import java.util.*;
class Once {
    static class Game {
        boolean valid=true;
        String system="Switch",filename="Bright.xci",link=null;
        boolean valid(Once store){return valid;}
    }
    static final String a="dev.eden.eden_emulator", b="org.yuzu.yuzu_emu";
    boolean ready=true,visible=true,closed,opening,throwing,noRoot;
    String profileTree="selected",profile=profileTree,display="",target="";
    Once owner=this, storage=this, prefs=this, status=this, navigator=this, worker=this;
    Object folder=this, confirmation;
    int revision, launches;
    Runnable pending;
    Set<Integer> pressed=new HashSet<>();
    ConsoleDialog question;
    Game game=new Game();
    List<Game> shown=new ArrayList<>(List.of(game));
    List<String> available=List.of(a,b);
    boolean isShowing(){return visible;}
    boolean isFinishing(){return false;}
    boolean isDestroyed(){return false;}
    boolean sameRoot(){return !noRoot;}
    void reset(){}
    void execute(Runnable r){r.run();}
    void runOnUiThread(Runnable r){pending=r;}
    Object getContext(){return this;}
    Object profileIdentity(){return this;}
    String getString(String key,String fallback){return profile;}
    void updateStatus(){}
    void open(Game g,String pkg){assert game==g;launches++;target=pkg;}
    void choosePeanut(Game g){throw new AssertionError("link method used on ROM");}
    void setText(String s){display=s;}
    static class PackageManager {
        static class NameNotFoundException extends Exception{}
        String getApplicationInfo(String pkg,int flags)throws NameNotFoundException{
            if(pkg.equals(b))throw new NameNotFoundException();
            return "Eden\nTest";
        }
        CharSequence getApplicationLabel(String name){return name;}
    }
    PackageManager getPackageManager(){return new PackageManager();}
    class Emulators {
        Emulators(Once o){}
        List<String> choices(String system,boolean manual){
            assert system.equals("Switch") && !manual;
            if(throwing)throw new SecurityException();
            return available;
        }
    }
    static class ShelfRocker {static void prepareChild(Object host,Object parent,Object dialog){}}
    interface Listener {void click(ConsoleDialog d,int which);}
    static class ConsoleDialog {
        String[] labels;
        boolean visible,cancelFocused;
        String msg;
        Listener listener;
        boolean isShowing(){return visible;}
        void show(){visible=true;}
        void focusCancel(){cancelFocused=true;}
        void select(int i){visible=false;listener.click(this,i);}
        static class Builder{
            ConsoleDialog d=new ConsoleDialog();
            Builder(Object c){}
            Builder setTitle(String title){return this;}
            Builder setMessage(String s){d.msg=s;return this;}
            Builder setNegativeButton(String label,Object handler){return this;}
            Builder setItems(String[] labels,Listener l){d.labels=labels; d.listener=l;return this;}
            ConsoleDialog create(){return d;}
        }
    }
""" + body + r"""
    void stale(int scenario,boolean beforePicker){
        choosePlayer(game);
        Runnable query=pending;
        choosePlayer(game);
        assert query==pending && opening && question==null;
        if(!beforePicker)query.run();
        switch(scenario){
            case 0:visible=false;break;
            case 1:closed=true;break;
            case 2:ready=false;break;
            case 3:profile="other";break;
            case 4:folder=null;break;
            case 5:folder=new Object();break;
            case 6:revision++;break;
            case 7:shown.clear();break;
            case 8:game.valid=false;break;
            case 9:noRoot=true;break;
        }
        if(beforePicker){query.run();assert question==null;}
        else question.select(0);
        assert !opening && launches==0;
    }
    void launch(int choice,String expected){
        choosePlayer(game);pending.run();
        assert !opening && question.cancelFocused && question.labels.length==2;
        assert question.labels[0].equals("Eden Test\n"+a) && question.labels[1].equals(b);
        assert question.msg.contains(game.filename) && question.msg.contains("read");
        ConsoleDialog pick=question;
        pick.select(choice);
        pick.select(choice);
        assert target.equals(expected) && launches==1;
    }
    void missing(boolean denied){
        throwing=denied;
        if(!denied)available=List.of();
        choosePlayer(game);pending.run();
        assert question.labels.length==0 && question.msg.contains("No matching");
        question.select(0);assert launches==0;
    }
    public static void main(String[] args){
        for(int i=0;i<10;i++){
            new Once().stale(i,true);
            new Once().stale(i,false);
        }
        new Once().launch(0,a);
        new Once().launch(1,b);
        new Once().missing(false);
        new Once().missing(true);
    }
}
"""
with tempfile.TemporaryDirectory() as folder:
    file=Path(folder)/'Once.java'
    file.write_text(java)
    subprocess.run(['java','-ea',file],check=True)
print('PASS one-time player, package labels, missing and denied apps, stale ROM and 20 interrupted choices')

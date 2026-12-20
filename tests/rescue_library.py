"""Offline contract checks and JDK-only tests of the recovery library and lifecycle methods."""
import json
from pathlib import Path
import re
import subprocess
import tempfile

java = Path(__file__).resolve().parents[1] / 'app/src/main/java/dev/thor/home'
main = (java/'MainActivity.java').read_text()
panel = (java/'LaunchPanel.java').read_text()
rescue = (java/'RescueLibrary.java').read_text()
gate = (java/'LaunchGate.java').read_text().split('package dev.thor.home;',1)[1]

def between(text, first, last):
    start = text.index(first)
    return text[start:text.index(last, start)]

for start, end in (
    ('private void finishOpening()', 'private void openPocket()'),
    ('protected void onPause()', 'super.onPause()'),
    ('protected void onDestroy()', 'super.onDestroy()')
):
    assert 'closeRescue();' in between(main,start,end), start
assert 'this::openRescue' in main and 'library.setOnClickListener(v->games.run())' in panel
assert 'library.setNextFocusDownId(controls.getId())' in panel
assert 'controls.setNextFocusDownId(lost?retry.getId():home.getId())' in panel
assert '!library.hasFocus()' in panel and 'library.setPressed(false)' in panel
for code in ('A', 'B', 'X', 'L1', 'R1'):
    assert 'KEYCODE_BUTTON_' + code in rescue
assert 'pressed.clear()' in rescue and '!pressed.remove(code)' in rescue
assert rescue.index('"titlePlayers",id') < rescue.index('"players",system')
assert 'ranks(settings.optJSONArray("favorites"))' in rescue
assert 'ranks(settings.optJSONArray("recent"))' in rescue
assert 'Comparator.comparingInt(g -> g.recent)' in rescue
assert 'query.matches(g.terms)' in rescue
assert 'if (bound==g)' in rescue and 'storage.close();' in rescue
assert not re.search(r"\b(?:getIntent|setResult|sendBroadcast|startActivity|grantUriPermission)\s*\(", rescue)
assert not re.search(r"\b(?:Log|WebView|Services|HttpURLConnection|FLAG_GRANT_\w+)\b", rescue)
assert set(re.findall(r"storage\.(\w+)\(", rescue)) <= {"profileIdentity", "sameRoot", "allows", "loadShelf", "art", "close"}
assert '"Android".equals(system)' in rescue and "storage.allows(uri)" in rescue
assert "UUID.nameUUIDFromBytes" in rescue and "Emulators.system(" in rescue
assert "game.filename.equals(" in rescue and "Document.MIME_TYPE_DIR" in rescue
assert "setPositiveButton(" in rescue and "setNegativeButton(" in rescue
assert "querySignal.cancel()" in rescue
handoff = between(rescue,'private void open(Game', 'private boolean readable')
for guard in ['if (closed || !isShowing()', 'readable(game)', 'storage.profileIdentity()!=folder',
              'game.valid(storage)', '!storage.sameRoot()', 'prefs.getString("profile"']:
    assert handoff.index(guard)<handoff.index('.launch(')
assert 'player.equals(game.pkg) ? game.core : ""' in handoff
pkg = json.loads(re.search(r'game\.pkg\.matches\(("[^"]+")\)',rescue)[1])
for candidate in ['com.retroarch.aarch64', 'org.example.player/.Main', 'a.b/a.b.Player$Entry']:
    assert re.fullmatch(pkg, candidate, re.ASCII)
for bad in ['x', '', 'file:///tmp', 'org.ab/../../escape', 'org.bad/;x', 'a.b\n', 'a.b/']:
    assert not re.fullmatch(pkg, bad, re.ASCII)
print('Recovery source checks passed for input, focus, profile routing, launch guards and cleanup.')

# Run the exact Activity open/close methods against small lifecycle doubles.
methods = between(main,'private void openRescue()', 'private void showNativeHome(')
source = """
import java.util.*;
class RescueTest {
    boolean running=true, homeChooserOpen, retryRequested, fail;
    int opened, closed, notices, focused;
    LaunchGate entrance=new LaunchGate();
    RescueTest pad=this;
    RescueLibrary rescue;
    void notice(String s){notices++;}
    void focusLibrary(){focused++;}
    int resumes;
    void finishOpening(){assert rescue==null;resumes++;}
    boolean isDestroyed(){return false;}
    boolean isFinishing(){return false;}
    interface Listener {void dismissed(Object dialog);}
    class RescueLibrary {
        Listener listener;
        RescueLibrary(RescueTest owner){}
        void show(){if(fail)throw new IllegalStateException();opened++;}
        void dismiss(){closed++;}
        void setOnDismissListener(Listener l){listener=l;}
    }
""" + methods + """
    void test(){
        openRescue();assert opened==0;
        entrance.reveal();
        homeChooserOpen=true;openRescue();homeChooserOpen=false;
        retryRequested=true;openRescue();retryRequested=false;
        running=false;openRescue();running=true;
        assert opened==0;
        openRescue();openRescue();assert opened==1;
        RescueLibrary first=rescue;
        closeRescue();closeRescue();assert closed==1 && rescue==null;
        openRescue();first.listener.dismissed(first);
        assert opened==2 && rescue!=null && focused==0 && resumes==0;
        rescue.listener.dismissed(rescue);assert rescue==null && focused==1 && resumes==1;
        fail=true;openRescue();assert notices==1 && rescue==null;
        fail=false;entrance.lost();openRescue();assert opened==3;
        closeRescue();entrance.close();openRescue();assert opened==3;
    }
    public static void main(String[] args){
        new RescueTest().test();
        for(int i=0;i<10;i++)new Handoff().test(i);
    }
}
class Handoff {
    Handoff owner=this, worker=this, status=this, storage=this, prefs=this;
    String profileTree="profile",romTree="roms",lastPlayer,lastCore;
    boolean closed,opening,ready=true,visible=true,readable=true,valid=true;
    int revision, calls;
    Object folder=this;
    Runnable result;
    class Game {
        String pkg="org.saved.player",core="saved",uri="content://doc/game",system="GBA";
        boolean valid(Handoff store){return valid;}
    }
    class Emulators {
        Emulators(Handoff owner){}
        String launch(String uri,String system,String player,String core){
            calls++;lastPlayer=player;lastCore=core;return "";
        }
    }
    void execute(Runnable task){task.run();}
    void runOnUiThread(Runnable task){result=task;}
    boolean readable(Game game){return readable;}
    boolean isShowing(){return visible;}
    boolean isDestroyed(){return false;}
    boolean isFinishing(){return false;}
    void setText(String s){}
    void dismiss(){closed=true;}
    Object profileIdentity(){return this;}
    boolean sameRoot(){return "roms".equals(romTree);}
    String getString(String key,String fallback){return key;}
""" + handoff + """
    void test(int scenario){
        Game game=new Game();
        if(scenario==7)readable=false;
        String player=scenario==9?"":game.pkg;
        open(game,player);
        Runnable pending=result;
        open(game,player);
        assert pending==result && calls==0;
        switch(scenario){
            case 0:closed=true;break;
            case 1:visible=false;break;
            case 2:revision++;break;
            case 3:folder=new Object();break;
            case 4:valid=false;break;
            case 5:romTree="changed";break;
            case 6:profileTree="changed";break;
        }
        pending.run();
        if(scenario<8){assert calls==0;return;}
        assert closed && calls==1 && lastPlayer.equals(player);
        assert lastCore.equals(scenario==9?"":"saved");
    }
}
""" + gate
with tempfile.TemporaryDirectory() as d:
    path = Path(d)/'RescueTest.java'
    path.write_text(source)
    subprocess.run(['java','-ea',str(path)],check=True)
print('Native rescue gate and 10 file handoff scenarios passed with JDK doubles.')

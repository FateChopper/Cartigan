"""Local note round-trip, storage isolation and launch style policy without a device."""
from pathlib import Path
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1] / 'app/src/main'
java = root / 'java/dev/thor/home'
model = (java / 'GameNotes.java').read_text().split('import java.util.ArrayList;')[1]
storage = (java / 'Storage.java').read_text()
key = storage[storage.index('    String notebookKey('):].split('\n    }', 1)[0] + '\n    }'
digest = storage[storage.index('    private static String hash('):storage.index('    void saveArt(')]
test = '''
import java.util.*;
import java.nio.charset.StandardCharsets;
class NoteCheck {
    record Folder(String rootKey) {}
    Folder presented, current;
    boolean closed;
''' + key + digest + r'''
    public static void main(String[] args) {
        NoteCheck test=new NoteCheck();
        assert test.notebookKey("Android","abc")==null;
        test.presented=test.current=new Folder(profileRootKey(null));
        String local=test.notebookKey("Android","abc");
        assert test.notebookKey("Android","")==null;
        assert !local.equals(test.notebookKey("Android","abd"));
        assert !local.equals(test.notebookKey("Switch","abc"));
        test.presented=new Folder(profileRootKey("card"));
        assert test.notebookKey("Android","abc")==null;
        test.current=test.presented;
        assert !local.equals(test.notebookKey("Android","abc"));
        test.presented=test.current=new Folder(profileRootKey(null));
        assert local.equals(test.notebookKey("Android","abc"));
        test.closed=true;
        assert test.notebookKey("Android","abc")==null;
        GameNotes items=new GameNotes("");
        items.write(0,"checkpoint");
        items.write(1,"επόμενο βήμα");
        items.toggle(1);
        items.write(1,"βήμα δύο");
        items=new GameNotes(items.save());
        assert !items.done(0) && items.done(1) && items.text(1).equals("βήμα δύο");
        items.remove(0);
        assert items.size()==1 && items.done(0);
        items.toggle(0);
        assert !items.done(0);
        String line="A".repeat(GameNotes.LENGTH);
        for(int i=1;i<40;i++) items.write(i,line);
        assert items.size()==32;
        assert new GameNotes(items.save()).save().equals(items.save());
        items.write(0,line+"B");
        items.write(0,"line\nbreak");
        assert items.text(0).equals("βήμα δύο");
        assert new GameNotes("empty\n0\n1   \n0ok\n1done\n?skip").save().equals("0ok\n1done");
        assert new GameNotes("1".repeat(100000)).size()==0;
        System.out.println("PASS notebook storage, profiles, game identity, Unicode, toggle, edit, deletion and bounds");
    }
}
''' + model
with tempfile.TemporaryDirectory() as tmp:
    file = Path(tmp) / 'NoteCheck.java'
    file.write_text(test)
    subprocess.run(['java', '-ea', str(file)], check=True)

js = (root / 'assets/app.js').read_text()
policy = js[js.index('const companionFaces='):js.index('function validArtSystem')]
policy += js[js.index('function companionForTitle('):js.index('function sameTitleTarget(')]
policy += js[js.index('function artRows('):js.index('function details(){',js.index('function artRows('))]
subprocess.run(['node', '-e', policy + """
const assert = require('node:assert/strict');
const dimSeconds=[5], dimLevels=[15], fadeMinutes=[0];
const p={companionSystems:{GB:{startBlack:true}},companionTitles:{}};
assert.equal(titleStyle({startBlack:"false"}),null);
assert.equal(companionForTitle("one","GB").startBlack,true);
const select=()=>artRows(p.companionTitles.one||{},patch=>{
  p.companionTitles.one=titleStyle({...p.companionTitles.one,...patch});
},p.companionSystems.GB).find(([title])=>title==="Start in OLED black")[1]();
select();
assert.equal(companionForTitle("one","GB").startBlack,false);
assert.equal(companionForTitle("two","GB").startBlack,true);
select();
assert.equal(companionForTitle("one","GB").startBlack,true);
select();
assert.equal(p.companionTitles.one,null);
assert.equal(companionForTitle("one","GB").startBlack,true);
console.log("PASS OLED inheritance and per-game overrides");
"""],check=True)

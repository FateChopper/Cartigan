"""Test the manual bridge, picker, library ownership and delayed replies with host Android doubles."""
from pathlib import Path
import subprocess
import tempfile

src = Path(__file__).resolve().parents[1] / 'app/src/main/java/dev/thor/home'
main = (src / 'MainActivity.java').read_text()
picker = (src / 'ManualPicker.java').read_text()
storage = (src / 'Storage.java').read_text()
assert main.index('if(!acceptsSession(command,session))return;') < main.index('case "manual":')
assert 'if(manuals.result(req,result,data))return;' in main
assert 'if(view==web)manuals.reset();' in main
assert 'manuals.reset();' in main.split('protected void onDestroy()')[1]
assert 'takePersistableUriPermission' not in picker
assert 'getData().toString()' not in picker

def method(text, name):
    start = text.index('    ' + name)
    return text[start:text.index('\n    }', start) + 6]

test = r"""
import java.util.*;
import java.util.concurrent.*;
import java.util.function.*;
import java.nio.charset.StandardCharsets;

class PickerTest extends Activity {
    final String BASE = "https://appassets.androidplatform.net/";
    boolean running = true, ready = true, dispatching, homeChooserOpen, focus = true;
    String webUrl = BASE + "index.html";
    Object pad;
    PickerTest web = this, media = this;
    boolean active() { return false; }
    boolean hasWindowFocus() { return focus; }
    String getUrl() { return webUrl; }
    int session = 1;
    String ticket = "12-34";
    Queue<Runnable> jobs = new ArrayDeque<>();
    Storage storage = new Storage();
    List<String> events = new ArrayList<>();
    boolean reject;
    ManualPicker manuals = new ManualPicker(this, storage, job -> {
        if (reject) throw new RejectedExecutionException();
        jobs.add(job);
    }, (type,data) -> {
        assert type.equals("manual") && !data.contains("content://") && !data.contains("file:/") : data;
        events.add(data);
    }, () -> session);
    final String game = "rom-" + UUID.nameUUIDFromBytes("library/Game.iso".getBytes(StandardCharsets.UTF_8));
    final String source = "content://library/Game.iso", pkg = "org.example.game";

    void send(String value, String id, String system, String uri) {
        JSONObject p = new JSONObject();
        p.put("value",value).put("id",id).put("system",system).put("uri",uri).put("ticket",ticket);
        String command = "manual";
        switch(command) {
""" + main[main.index('case "manual":'):main.index('case "peanutFolder":')] + r"""
        }
    }
    void send(String value) { send(value,game,"GameCube",source); }
    String last() { return events.get(events.size()-1); }
    void terminal(boolean attached) {
        assert last().contains("busy=false") && last().contains("attached="+attached) && last().contains("ticket="+ticket) : last();
    }
    void picked() {
        assert manuals.result(request, RESULT_OK, new Intent("return").addFlags(1));
    }
    void test() {
        storage.setGame(game,"GameCube"); // Disc game with no fingerprint URL
        assert !manuals.result(1, RESULT_OK, null);
        webUrl = "https://example.com/";
        send("choose");
        assert events.isEmpty() && launches == 0;
        webUrl = BASE + "index.html";
        send("status"); terminal(false);
        send("choose",game,"Switch",source);
        send("choose",game,"GameCube","content://library/Other");
        send("choose",game,"GameCube","content://outside/Game.iso");
        send("choose",pkg,"Android","org.other");
        send("choose","org.other","Android","org.other");
        focus = false; send("choose"); focus = true;
        assert launches == 0;
        blocked = true; send("choose"); terminal(false); blocked = false;
        send("choose");
        assert launches == 1 && !manuals.result(101, RESULT_OK, null);
        assert manuals.result(request, 0, null);
        terminal(false); assert jobs.isEmpty();
        send("choose"); manuals.result(request, RESULT_OK, new Intent("return"));
        terminal(false); assert jobs.isEmpty();
        send("choose"); Intent local = new Intent("return").addFlags(1);
        local.uri = Uri.parse("file:///private/file");
        manuals.result(request, RESULT_OK, local);
        terminal(false); assert jobs.isEmpty();

        send("choose"); picked();
        assert jobs.size() == 1 && last().contains("busy=true");
        ticket = "12-35";
        send("status"); assert last().contains("busy=true") && last().contains("ticket=12-35");
        ticket = "12-36";
        send("status",pkg,"Android",pkg); terminal(false);
        send("remove"); terminal(false); assert jobs.size() == 1;
        jobs.remove().run();
        ticket = "12-35"; terminal(true);
        assert events.get(events.size()-2).contains("ticket=12-34");
        ticket = "12-37";
        assert ManualStore.keys.contains(storage.notebookKey("GameCube",game));
        send("choose"); manuals.result(request,0,null); terminal(true);
        reject = true; send("remove"); terminal(true); reject = false;
        send("remove"); jobs.remove().run(); terminal(false);

        send("choose",pkg,"Android",pkg); picked();
        installed = false; jobs.remove().run(); terminal(false);
        installed = true;
        send("choose",pkg,"Android",pkg); picked(); jobs.remove().run(); terminal(true);
        assert ManualStore.keys.contains(storage.notebookKey("Android",pkg));
        send("choose"); storage.current.romFiles = new HashMap<>(storage.current.romFiles);
        picked(); terminal(false); assert jobs.isEmpty();
        send("choose"); picked();
        storage.current.romFiles = new HashMap<>(storage.current.romFiles);
        jobs.remove().run(); terminal(false);
        assert ManualStore.keys.size() == 1;
        send("choose"); picked();
        int before = events.size();
        session++;
        jobs.remove().run();
        assert events.size() == before && ManualStore.keys.size() == 1;
        send("choose"); manuals.reset();
        send("choose"); terminal(false);
        picked(); assert jobs.isEmpty();
        send("choose"); picked();
        before = events.size();
        storage.current = new Storage.Folder();
        jobs.remove().run();
        assert events.size() == before && ManualStore.keys.size() == 1;
        storage.current = storage.presented;
        send("choose"); picked(); before = events.size();
        destroyed = true;
        jobs.remove().run();
        assert events.size() == before && ManualStore.keys.size() == 1;
        System.out.println("ManualPicker passed: app and ROM ownership, URI gates, cancellation, busy, stale sessions and teardown");
    }
    public static void main(String[] args) { new PickerTest().test(); }
}

class JSONObject extends HashMap<String,Object> {
    public JSONObject put(String key, Object value) { super.put(key,value); return this; }
    String optString(String key) { return (String)getOrDefault(key,""); }
}
class JSONException extends RuntimeException {}
record Uri(String raw) {
    static Uri parse(String s) { return new Uri(s); }
    String getScheme() { return raw.split(":")[0]; }
    String getAuthority() { return raw.split("/")[2]; }
}
class Intent {
    static final String ACTION_OPEN_DOCUMENT = "open", CATEGORY_OPENABLE = "openable";
    static final int FLAG_GRANT_READ_URI_PERMISSION = 1;
    String action, category, type;
    int flags;
    Uri uri = Uri.parse("content://private/selected-manual.pdf");
    Intent(String action) { this.action = action; }
    Intent addCategory(String value) { category = value; return this; }
    Intent addFlags(int value) { flags |= value; return this; }
    Intent setType(String value) { type = value; return this; }
    int getFlags() { return flags; }
    Uri getData() { return uri; }
}
class Activity {
    static final int RESULT_OK = -1;
    boolean destroyed, blocked, installed = true;
    int request, launches;
    boolean isDestroyed() { return destroyed; }
    boolean isFinishing() { return false; }
    Activity getPackageManager() { return this; }
    Intent getLaunchIntentForPackage(String pkg) {
        return installed && "org.example.game".equals(pkg) ? new Intent("app") : null;
    }
    void runOnUiThread(Runnable r) { r.run(); }
    void startActivityForResult(Intent intent,int code) {
        if (blocked) throw new SecurityException();
        assert intent.flags == 1 && intent.action.equals("open")
            && intent.category.equals("openable") && intent.type.equals("application/pdf");
        request = code;
        launches++;
    }
}
class ManualStore {
    static final Set<String> keys = new HashSet<>();
    ManualStore(Activity a) {}
    static Uri uri(Activity a,String key) { return keys.contains(key) ? Uri.parse("file:///private/book") : null; }
    String copy(String key,Uri uri,BooleanSupplier current) {
        assert current.getAsBoolean() && uri.getScheme().equals("content");
        keys.add(key); return "Saved.";
    }
    String remove(String key,BooleanSupplier current) {
        assert current.getAsBoolean(); keys.remove(key); return "Removed.";
    }
}
class Storage {
    static class Folder {
        Map<String,IndexedRom> romFiles = new HashMap<>();
        String rootKey = "profile";
    }
    Folder current = new Folder(), presented = current;
    boolean closed;
    boolean allows(String s) { return s.startsWith("content://library/"); }
    void setGame(String id,String system) { current.romFiles.put(id,new IndexedRom(system,null)); }
    String getDocumentId(Uri u) { return u.raw().split("/")[3]; }
    Object profileIdentity() { return presented == current ? presented : null; }
""" + '\n'.join(method(storage,name) for name in [
    'private static final class IndexedRom', 'private IndexedRom indexedRom(', 'private String documentKey(',
    'Object manualIndex(', 'boolean manualRom(', 'String notebookKey(', 'private static String hash('
]) + '\n}\n' + picker[picker.index('final class ManualPicker'):]
with tempfile.TemporaryDirectory() as tmp:
    path = Path(tmp) / 'PickerTest.java'
    path.write_text(test)
    subprocess.run(['java','-ea','--source','17',str(path)],cwd=tmp,check=True)

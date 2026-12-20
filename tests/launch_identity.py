"""Route scanner and package-manager identities through Home and the native notebook gates."""
from pathlib import Path
import subprocess
import tempfile

tests = Path(__file__).resolve().parent
src = tests.parent / 'app/src/main/java/dev/thor/home'
storage = (src / 'Storage.java').read_text()
emulators = (src / 'Emulators.java').read_text()
fingerprints = (src / 'RomFingerprint.java').read_text()
host = (src / 'MainActivity.java').read_text()
launch = host[host.index('case "launchPeanut":'):host.index('private final Runnable handoffTimeout')]
assert launch.index('storage.launchOrigin(system,id,uri,titleLink)') < launch.index('if(originSystem==null)') < launch.index('dispatching=true')
assert 'storage.notebookKey(originSystem,noteId)' in launch
assert '!storage.allows(uri) || !storage.sameRoot()' in launch

def excerpt(text, start, end):
    i = text.index(start)
    return text[i:text.index(end, i)]

probe = r"""
import java.util.*;
import java.net.URLEncoder;
import java.net.URLDecoder;
import java.nio.charset.StandardCharsets;

class Identity {
    final Uri romTree = new Uri("content://documents/tree/primary%3AGames");
    boolean closed, access = true;
    boolean sameRoot() { return access; }
    final Identity activity = this;
    void runOnUiThread(Runnable r) { r.run(); }
    void emit(String event,String data) { assert "roms".equals(event); }
    boolean hasStoredArt(Folder f, String id) { return false; }
    static class Folder {
        Map<String,IndexedRom> romFiles = Map.of();
        String rootKey = "profile-A";
    }
    Folder current = new Folder(), presented = current;
    Set<String> indexedIds;
    Map<String,String> adjacent;
    int indexedTitles;

    static class ContentResolver { static final String SCHEME_CONTENT = "content"; }
    record Uri(String path) {
        static Uri parse(String path) { return new Uri(path); }
        String getAuthority() { return path.split("/")[2]; }
        String getScheme() { return path.split(":")[0]; }
        public String toString() { return path; }
    }
    String getTreeDocumentId(Uri tree) { return "primary:Games"; }
    String getDocumentId(Uri uri) {
        return URLDecoder.decode(uri.path.split("/document/")[1], StandardCharsets.UTF_8);
    }
    Uri buildDocumentUriUsingTree(Uri tree, String doc) {
        return new Uri(tree+"/document/"+URLEncoder.encode(doc,StandardCharsets.UTF_8).replace("+","%20"));
    }
""" + excerpt(storage,'    String notebookKey(', '    private volatile boolean closed;') + excerpt(
    storage,'    boolean allows(String uri)', '    // Existing and hand-picked') + excerpt(
    storage,'    Object profileIdentity()', '    boolean protectedArt(') + excerpt(
    storage,'    private void publishRoms(', '    void save(String json)') + excerpt(
    storage,'    private static String hash(', '    private static String profileRootKey(') + """
    static class RomFingerprint {
""" + excerpt(fingerprints,'    static boolean supported(', '    static String read(') + """
    }
    static class Emulators {
""" + excerpt(emulators,'    private static final Map', '    // Manual routing') + """
    }
    JSONObject installed(String pkg,String label) {
""" + excerpt(emulators,'        JSONObject item = new JSONObject().put("id",pkg)', '        if (Peanuts.family(pkg))') + """
        return item;
    }
    JSONObject scan(String path) {
        String doc = "primary:Games/" + path, name = path.substring(path.lastIndexOf('/')+1);
        Uri root = romTree;
        String system = Emulators.system("Games/" + path);
        assert system != null;
""" + excerpt(storage,"                    int ext = name.lastIndexOf('.');", '                    size += game.toString()') + r"""
        return game;
    }
    String opened, staged;
    boolean failed, rejected;
    void failLaunch(String token, String message) { failed=true; }
    void routeScreens() {}
    void cancelTestKey() {}
    void mode(String value) {}
    void stageNotebook(String key, boolean black) { staged=key; }
    void stageCompanion(String face,boolean still,int delay,int blackAfter,int spinRate,int level) {}
    String launchPeanut(String pkg,Object title) {
        assert "dev.nxnative.android.peanuts".equals(pkg);
        opened=(String)title;
        return rejected ? "Unavailable" : "";
    }
    String launch(String uri,String system,String pkg,String core) {
        opened=uri;
        return rejected ? "Unavailable" : "";
    }
""" + excerpt(host, '    private static boolean companionFor(', '    // ACTION_BATTERY_CHANGED') + r"""
    void start(String command,JSONObject p) {
        opened=staged=null;
        failed=false;
        Identity hardware=this,storage=this,emulators=this;
        boolean running=true,dispatching=false,paired=true,docked=false;
        int launchSession,session=1;
        String launchToken,launchId,display="auto",system=p.optString("system");
        switch(command) {
""" + excerpt(launch,'case "launchPeanut":','                                // Only an accepted intent') + r"""
                            }
                            break;
        }
    }
    void take(JSONObject row) {
        String id=row.getString("id"), system=row.getString("system"), uri=row.getString("uri");
        if (system.equals("Android")) assert id.equals(uri);
        else assert id.equals(documentKey(uri));
        assert notebookKey(system,id).equals(notebookKey(launchOrigin(system,id,uri,false),id));
        start("launch",row);
        assert !failed && uri.equals(opened) && notebookKey(system,id).equals(staged);
    }
    void test() throws Exception {
        JSONArray games=new JSONArray();
        JSONObject source=scan("Switch/Track [010074A01BF12000].nsp");
        JSONObject target=scan("Peanuts/Track [010074A01BF12000].nup");
        JSONObject other=scan("Switch/Other.xci");
        JSONObject raw=scan("Pokémon Mini/Démo + Mix.min");
        games.addAll(List.of(source,target,other,raw,scan("GameCube/Track.iso"),scan("3DS/Alpha.3ds"),
                             scan("Peanuts/Other [010074A01BF14000].nutshell")));
        publishRoms(games);
        for (JSONObject game:games) take(game);
        take(installed("com.retroarch.aarch64","RetroArch"));
        assert romUri(raw.getString("id")).equals(raw.getString("uri"));
        String id=source.getString("id"), uri=target.getString("uri"), fileId=target.getString("id");
        assert romUri(id)==null && romUri(fileId)==null;
        String note=notebookKey("Switch",id);
        String title="010074A01BF12000";
        JSONObject shortcut=new JSONObject().put("titleId",title).put("pkg","dev.nxnative.android.peanuts");
        start("launchPeanut",shortcut);
        assert !failed && title.equals(opened) && notebookKey("",title).equals(staged);
        shortcut.put("id",id);
        start("launchPeanut",shortcut);
        assert !failed && title.equals(opened) && note.equals(staged);
        JSONObject file=new JSONObject().put("id",id).put("uri",uri).put("system","Peanuts Native");
        start("launch",file);
        assert !failed && uri.equals(opened) && note.equals(staged);
        rejected=true;
        start("launch",file);
        assert failed && staged==null;
        rejected=false;
        start("launchPeanut",shortcut.put("dual",true));
        assert !failed && title.equals(opened) && staged==null;
        shortcut.remove("dual");
        assert note.equals(notebookKey(launchOrigin("",id,"",true),id));
        assert note.equals(notebookKey(launchOrigin("Peanuts Native",id,uri,false),id));
        assert !note.equals(notebookKey("Peanuts Native",fileId));
        assert !note.equals(notebookKey("Switch",other.getString("id")));
        assert launchOrigin("",fileId,"",true)==null;
        assert launchOrigin("",raw.getString("id"),"",true)==null;
        assert launchOrigin("Peanuts Native",id,other.getString("uri"),false)==null;
        assert launchOrigin("Peanuts Native",fileId,source.getString("uri"),false)==null;
        assert launchOrigin("Peanuts Native",id,uri.replace("documents","outside"),false)==null;
        assert launchOrigin("","","",true).equals(""); // Direct app shortcut has no library entry.
        access=false;
        for (JSONObject row:List.of(source,file,shortcut,raw)) {
            start(row==shortcut?"launchPeanut":"launch",row);
            assert failed && opened==null && staged==null;
        }
        take(installed("org.mozilla.firefox","Firefox"));
        assert launchOrigin("",id,"",true)==null;
        access=true;
        current=new Folder();
        assert launchOrigin("",id,"",true)==null && notebookKey("Switch",id)==null;
        current.rootKey="profile-B";
        presented=current;
        publishRoms(games);
        assert !note.equals(notebookKey("Switch",id));
        source.put("uri",other.getString("uri")); // External index changed on disk
        publishRoms(games);
        assert launchOrigin("",id,"",true)==null;
        start("launchPeanut",shortcut);
        assert failed && opened==null && staged==null;
    }
    public static void main(String[] args) throws Exception { new Identity().test(); }
}
class JSONObject extends HashMap<String,Object> {
    public JSONObject put(String k,Object v){super.put(k,v);return this;}
    Object opt(String k){return get(k);}
    String optString(String k,String fallback){return (String)getOrDefault(k,fallback);}
    boolean optBoolean(String k){return optBoolean(k,false);}
    boolean optBoolean(String k,boolean fallback){return (boolean)getOrDefault(k,fallback);}
    int optInt(String k,int fallback){return (int)getOrDefault(k,fallback);}
    JSONObject optJSONObject(String k){return (JSONObject)get(k);}
    String optString(String k){return (String)getOrDefault(k,"");}
    String getString(String k){return (String)get(k);}
}
class JSONArray extends ArrayList<JSONObject> {
    JSONObject getJSONObject(int i) { return get(i); }
    int length() { return size(); }
}
"""
with tempfile.TemporaryDirectory() as tmp:
    test = Path(tmp) / "Identity.java"
    test.write_text(probe)
    subprocess.run(['java','-ea','--source','17',str(test)],cwd=tmp,check=True)
print('PASS native scanner, Android apps, launch routing and private notes across profiles and both Switch-to-Peanuts routes')

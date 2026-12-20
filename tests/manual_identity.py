"""Route scanner and package-manager identities through Home and the native notebook gates."""
import json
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
    Object profileIdentity() { return current == presented ? current : null; }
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
    void take(JSONObject row) {
        String id=row.getString("id"), system=row.getString("system"), uri=row.getString("uri");
        if (system.equals("Android")) assert id.equals(uri);
        else assert manualRom(id,system,uri);
        assert notebookKey(system,id).equals(notebookKey(launchOrigin(system,id,uri,false),id));
        System.out.println(system+"\t"+id+"\t"+uri);
    }
    void test() throws Exception {
        JSONArray games=new JSONArray();
        JSONObject source=scan("Switch/Track [010074A01BF12000].nsp");
        JSONObject target=scan("Peanuts/Track [010074A01BF12000].nup");
        JSONObject other=scan("Switch/Other.xci");
        JSONObject raw=scan("Pokémon Mini/Démo + Mix.min");
        games.addAll(List.of(source,target,other,raw,scan("GameCube/Track.iso"),scan("3DS/Alpha.3ds")));
        publishRoms(games);
        for (JSONObject game:games) take(game);
        take(installed("org.example.game","Track"));
        assert romUri(raw.getString("id")).equals(raw.getString("uri"));
        String id=source.getString("id"), uri=target.getString("uri"), fileId=target.getString("id");
        assert romUri(id)==null && romUri(fileId)==null;
        assert !manualRom(id,"Peanuts Native",source.getString("uri"));
        assert !manualRom(id,"Switch",other.getString("uri"));
        String note=notebookKey("Switch",id);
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
    }
    public static void main(String[] args) throws Exception { new Identity().test(); }
}
class JSONObject extends HashMap<String,Object> {
    public JSONObject put(String k,Object v){super.put(k,v);return this;}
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
    result = subprocess.run(['java','-ea','--source','17',str(test)],cwd=tmp,check=True,
                            stdout=subprocess.PIPE,text=True)
    rows = [dict(zip(('system','id','uri'),line.split('\t'))) for line in result.stdout.splitlines()]
    assert len(rows)==7
    subprocess.run(['node',str(tests/'manual_setup.cjs'),'--native-rows',json.dumps(rows)],cwd=tmp,check=True)
print('PASS native scanner, apps, private notes and manuals across profiles, systems and both Switch-to-Peanuts routes')

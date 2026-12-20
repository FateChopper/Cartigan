"""Count index work without timing the host or requiring an Android device."""
from pathlib import Path
from subprocess import run
from tempfile import TemporaryDirectory

storage = (Path(__file__).resolve().parents[1] / 'app/src/main/java/dev/thor/home/Storage.java').read_text()


def excerpt(start, end):
    first = storage.index(start)
    return storage[first:storage.index(end, first)]


fixture = """
import java.util.*;

class Check {
""" + excerpt('    private static final class IndexedRom', '    private IndexedRom indexedRom(') + """
    static class Folder extends HashSet<String> {
        Map<String,IndexedRom> romFiles;
        boolean has(String key) { return contains(key); }
    }
    static class JSONObject extends HashMap<String,Object> {
        String getString(String key) { return (String)get(key); }
        String optString(String key) { return (String)getOrDefault(key, ""); }
    }
    static class JSONArray extends ArrayList<JSONObject> {
        JSONObject getJSONObject(int i) { return get(i); }
        int length() { return size(); }
        public String toString() { return "snapshot"; }
    }
    static class RomFingerprint {
        static boolean supported(String system, String name) { return name.endsWith(".gb"); }
    }
    Folder current = new Folder(), presented = current;
    Check activity = this;
    int indexedTitles, hashes, grants, deliveries;
    boolean closed;
    Set<String> indexedIds;
    Map<String,String> adjacent = new HashMap<>();
    String hash(String key) { hashes++; return key; }
    String documentKey(String uri) { throw new AssertionError("Non-Switch title rehashed"); }
    boolean allows(String uri) { grants++; return uri.startsWith("tree:"); }
    void runOnUiThread(Runnable task) { task.run(); }
    void emit(String type, String data) {
        assert type.equals("roms") && data.equals("snapshot");
        deliveries++;
    }
""" + excerpt('    Object profileIdentity()', '    private SharedPreferences prefs') + excerpt(
    '    private void publishRoms(', '    void save(String json)') + """
    void verify() throws Exception {
        JSONArray games = new JSONArray();
        for (int i=0; i<20000; i++) {
            JSONObject row = new JSONObject();
            String id = "rom-" + i;
            row.put("id", id);
            row.put("system", i<2 ? "PS1" : "GB");
            row.put("path", i<2 ? "PS1/" + id + ".chd" : "GB/" + id + ".gb");
            row.put("uri", i==4 ? "other:rom" : "tree:" + id);
            row.put("hasArt", true);
            switch(i) {
                case 0, 4 -> row.put("adjacent", "tree:preview");
                case 1 -> current.add("art-" + id + ".bin");
                case 2 -> current.add("auto-" + id + ".bin");
                case 3 -> row.put("adjacent", "other:preview");
            }
            games.add(row);
        }
        publishRoms(games);
        assert current.romFiles.get("rom-0")==current.romFiles.get("rom-1");
        assert current.romFiles.get("rom-0").rawUri==null;
        assert current.romFiles.get("rom-2").rawUri.equals("tree:rom-2");
        assert hashes==19999 && grants==5 : hashes + " keys and " + grants + " URI checks";
        assert adjacent.equals(Map.of("rom-0", "tree:preview"));
        assert deliveries==1 && indexedTitles==20000 && indexedIds.size()==20000;
        for (int i=0; i<games.size(); i++) {
            JSONObject row = games.get(i);
            assert !row.containsKey("adjacent");
            assert (i<3 ? Boolean.TRUE.equals(row.get("hasArt")) : !row.containsKey("hasArt"));
        }
        hashes=0;
        for (int i=0; i<games.size(); i++) {
            String id = "rom-" + i;
            assert hasArt(id)==(i<3);
        }
        assert !hasArt(null) && hashes==19999;
        assert protectedArt("rom-0") && protectedArt("rom-1") && !protectedArt("rom-2");
    }
    public static void main(String[] args) throws Exception { new Check().verify(); }
}
"""
with TemporaryDirectory() as tmp:
    test = Path(tmp) / 'Check.java'
    test.write_text(fixture)
    run(['javac', '--release', '17', test], check=True)
    run(['java', '-ea', '-cp', tmp, 'Check'], check=True)
print('PASS 20,000 rows, 19,999 keys per pass, 5 nonempty URI checks, cover precedence and grant checks')

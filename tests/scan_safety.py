"""Fault-inject Android preference commits and media writes in the shipped Java logic."""
from pathlib import Path
import subprocess
import tempfile

src = (Path(__file__).resolve().parents[1] / 'app/src/main/java/dev/thor/home/Storage.java').read_text()
logic = src[src.index('        private String scanGuard()'):src.rindex('\n    }\n}')]
# Use simple stand-ins for Android JSON and preferences. The actual slot and
# transaction methods, their order, and cancellation checks run unchanged.
start = logic.index('        private boolean validPayload(')
logic = logic[:start] + '''
    boolean validPayload(String k,String v) {return v.startsWith("[");}
''' + logic[logic.index('        String read(',start):]
java = """
import java.io.*;
import java.util.*;
import java.util.concurrent.atomic.AtomicReference;
import java.nio.charset.StandardCharsets;

class ScanSafety {
    record Uri(String id) { public String toString(){return id;} }
    static class CancellationSignal {
        boolean canceled;
        void cancel(){canceled=true;}
        boolean isCanceled(){return canceled;}
    }
    static class Prefs extends HashMap<String,String> {
        int failAt;
        Prefs edit(){return this;}
        Prefs putString(String k,String v){put(k,v);return this;}
        Prefs remove(String k){super.remove(k);return this;}
        String getString(String k,String v){return getOrDefault(k,v);}
        boolean commit(){return --failAt != 0;}
    }
    Prefs prefs = new Prefs();
    Uri directory = new Uri("profile-card"), romTree = new Uri("first");
    final String rootKey = profileRootKey(directory.toString());
    Map<String,byte[]> slots = new HashMap<>();
    AtomicReference<CancellationSignal> activeScan = new AtomicReference<>();
    boolean closed, truncated, interrupt;
    ScanSafety activity=this;
    CancellationSignal reviewToken;
    void hideScanReview(){}
    void runOnUiThread(Runnable task){task.run();}
    boolean has(String name){return slots.containsKey(name);}
    byte[] get(String name) throws IOException {return slots.get(name);}
    void put(String name,byte[] data) {
        slots.put(name, truncated ? Arrays.copyOf(data,8) : data);
        if(interrupt)cancelScan();
    }
""" + src[src.index('    private static String hash('):src.index('    void saveArt(')] + \
    src[src.index('    private void cancelScan()'):src.index('    // The serial writer changes')] + logic + r'''
    static void check(boolean ok){if(!ok)throw new AssertionError();}
    void simulate(int mode) throws IOException {
        prefs.put(rootKey,"first");
        String historyKey=rootKey+"-previous";
        prefs.put(historyKey,"earlier");
        prefs.put(profileRootKey(null),"local-only");
        write("index","[1]");
        CancellationSignal token = new CancellationSignal();
        activeScan.set(token);
        prefs.failAt = mode<=2 ? mode : 0;
        truncated = mode == 3;
        interrupt = mode == 4;
        boolean failed = false;
        try { commitIndex(new Uri("second"),"[2]",token); }
        catch (IOException expected) { failed=true; }
        check(failed == (mode>=1 && mode<=3));
        check(token.isCanceled() == interrupt);
        String wanted = mode==0 ? "second" : "first";
        check(wanted.equals(romTree.toString()) && wanted.equals(prefs.get(rootKey)));
        check((mode==0 ? "first" : "earlier").equals(prefs.get(historyKey)));
        check("local-only".equals(prefs.get(profileRootKey(null))) && !prefs.containsKey("roms"));
        ScanSafety reopened = new ScanSafety();
        reopened.prefs=prefs;
        reopened.slots=slots;
        check((mode==0 ? "[2]" : "[1]").equals(reopened.read("index")));
        reopened.commitIndex(new Uri("third"),"[3]",new CancellationSignal());
        check("[3]".equals(reopened.read("index")) && "third".equals(prefs.get(rootKey)));
        check(wanted.equals(prefs.get(historyKey)));
        reopened.commitIndex(new Uri("third"),"[4]",new CancellationSignal());
        check(wanted.equals(prefs.get(historyKey))); // Same-folder rescan.
        reopened.commitIndex(new Uri(wanted),"[5]",new CancellationSignal());
        check("third".equals(prefs.get(historyKey)) && wanted.equals(prefs.get(rootKey)));
    }
    void preview() throws IOException {
        write("index","[1]");
        write("index","[2]");
        check(reviewIndex().equals("[2]"));
        Map<String,byte[]> saved=new HashMap<>(slots);
        for(int i=0;i<5;i++){
            blocked.clear();prefs.clear();slots.clear();slots.putAll(saved);
            switch(i) {
                case 0 -> slots.remove("index0.bin");
                case 1 -> prefs.put(scanGuard(),"index0.bin");
                case 2 -> blocked.add("index");
                case 3 -> slots.put("index0.bin",saved.get("index1.bin"));
                case 4 -> slots.put("index0.bin",new byte[]{1,2});
            }
            try {reviewIndex();throw new AssertionError("Bad slot accepted");}
            catch(IOException expected){}
            check(versions.get("index")==2L && !recovered);
        }
    }
    void protectUnreadable() throws IOException {
        write("index","[1]");
        write("index","[2]");
        versions.put("index",1L);
        blocked.add("index");
        try {
            commitIndex(new Uri("other"),"[3]",new CancellationSignal());
            throw new AssertionError("Blocked slot accepted a write");
        } catch (IOException expected) {}
        check(!prefs.containsKey(scanGuard()));
        blocked.clear();
        check("[2]".equals(read("index")));
    }
    public static void main(String[] args)throws Exception {
        new ScanSafety().preview();
        new ScanSafety().protectUnreadable();
        for(int mode=0;mode<5;mode++)new ScanSafety().simulate(mode);
        System.out.println("Passed new tree, failed staging, failed preference commit, short write, cancellation, reopen and retry.");
    }
}
'''
with tempfile.TemporaryDirectory() as tmp:
    path = Path(tmp) / 'ScanSafety.java'
    path.write_text(java)
    subprocess.run(['java','--source','17',path], check=True)
walk = src[src.index('    private void walk('):src.index('    private static byte[] readLimited(')]
assert walk.index('current.commitIndex(') < walk.index('publishRoms(')
assert 'rows != c.getCount()' in walk and 'count == 0 && indexedTitles > 0' in walk
assert 'resolver.query(uri,COLUMNS,null,null,null,token)' in src
picker = src[src.index('    boolean result('):src.index('    void load()')]
assert 'startScan(tree)' in picker and 'romTree =' not in picker and 'putString("roms"' not in picker

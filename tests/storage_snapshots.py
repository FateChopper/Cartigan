"""Run the shipped slot reader/writer against a fault-injecting document store."""
from pathlib import Path
import subprocess
import tempfile

src = (Path(__file__).resolve().parents[1] / 'app/src/main/java/dev/thor/home/Storage.java').read_text()
methods = src[src.index('        void putVerified('):src.rindex('\n    }\n}')]
# android.jar contains JSON stubs. Inject a deterministic shape predicate here
# to test the selection path. The Android build uses its actual JSON decoder.
start = methods.index('        private boolean validPayload(')
methods = methods[:start] + '''
    boolean validPayload(String key,String value) {
        return value.startsWith("profile".equals(key) ? "{" : "[");
    }
''' + methods[methods.index('        String read(', start):]
java = """
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.*;

class StorageSnapshots {
    Map<String,byte[]> store = new HashMap<>();
    boolean pendingSlot(String name) {return false;}
    String unavailable;
    boolean truncate;
    boolean has(String name) {return store.containsKey(name);}
    byte[] get(String name) throws IOException {
        if (name.equals(unavailable)) throw new IOException("SD unavailable");
        return store.get(name);
    }
    void put(String name,byte[] data) {
        store.put(name,truncate ? Arrays.copyOf(data, data.length/2) : data);
    }
""" + src[src.index('    private static String hash('):src.index('    void saveArt(')] + methods + r'''
    void check(boolean condition) {if (!condition) throw new AssertionError();}
    interface Op {void run() throws IOException;}
    void fails(Op op) throws Exception {
        try { op.run(); throw new AssertionError("Expected storage failure"); }
        catch (IOException expected) {}
    }
    void verify(String k,String first,String second) throws Exception {
        check(read(k)==null);
        write(k,first);
        byte[] original = store.get(k+"1.bin");
        truncate = true;
        fails(()->write(k,second));
        fails(()->write(k,second));
        check(store.get(k+"1.bin")==original && versions.get(k)==1);
        truncate = false;
        check(first.equals(read(k)) && recovered);
        write(k,second);
        check(second.equals(read(k)));
        store.put(k+"0.bin", ("2\n"+hash("bad")+"\nbad").getBytes(StandardCharsets.UTF_8));
        check(first.equals(read(k)));
        write(k,second);
        unavailable = k+"0.bin";
        check(first.equals(read(k)));
        fails(()->write(k,first));
        StorageSnapshots reopened = new StorageSnapshots();
        reopened.store=store;
        check(second.equals(reopened.read(k)));
        store.put(k+"1.bin",new byte[0]);
        store.put(k+"0.bin",new byte[0]);
        fails(()->read(k));
    }
    public static void main(String[] args) throws Exception {
        new StorageSnapshots().verify("profile","{}","{\"title\":\"你好\"}");
        new StorageSnapshots().verify("index","[]","[{\"id\":\"game\"}]");
        System.out.println("Passed repeated short writes, malformed data, unavailable slot and reopen for both stores.");
    }
}
'''
with tempfile.TemporaryDirectory() as tmp:
    test = Path(tmp) / 'StorageSnapshots.java'
    test.write_text(java)
    subprocess.run(['java', '--source', '17', test], check=True)

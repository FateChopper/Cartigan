"""Exercise actual ManualStore file I/O and rollback with fake Android provider, prefs and PDF parser."""
from pathlib import Path
import re
import subprocess
import tempfile

source = Path(__file__).resolve().parents[1] / "app/src/main/java/dev/thor/home/ManualStore.java"
store = re.sub(r'(?m)^(package |import android\.).*$', '', source.read_text())
tests = r"""
import java.util.Arrays;
import java.util.HashMap;
import java.util.concurrent.*;

class ManualStoreTest {
    static final int LIMIT = 32 * 1024 * 1024;
    static final Uri DOC = new Uri("content", "files", null);
    static final String KEY = "profile-game", SAVED = "Game manual saved.";
    static final Context app = new Context();
    static final ManualStore store = new ManualStore(app);
    static boolean active = true;

    static String copy(String key, Uri uri) {
        return store.copy(key, uri, () -> active);
    }

    static String remove() {
        return store.remove(KEY, () -> active);
    }

    static File linked() {
        return ManualStore.uri(app, KEY).file();
    }

    static void retained(File old) {
        assert old.isFile() && linked().equals(old);
        assert old.getParentFile().list().length == 1 : "orphan after failed operation";
    }

    static void lateImport(boolean remove) throws Exception {
        CountDownLatch reading = new CountDownLatch(1), release = new CountDownLatch(1);
        app.onOpen = () -> {
            reading.countDown();
            try {
                if (!release.await(5,TimeUnit.SECONDS)) throw new AssertionError("blocked provider");
            } catch (InterruptedException error) { throw new AssertionError(error); }
        };
        FutureTask<String> delayed = new FutureTask<>(() -> copy(KEY,DOC));
        new Thread(delayed).start();
        File next = null;
        try {
            assert reading.await(5,TimeUnit.SECONDS);
            if (remove) assert remove().equals("Game manual removed.");
            else {
                assert copy(KEY,DOC).equals(SAVED);
                next = linked();
            }
        } finally {
            release.countDown();
        }
        assert !SAVED.equals(delayed.get(5,TimeUnit.SECONDS));
        if (remove) assert ManualStore.uri(app,KEY)==null;
        else retained(next);
    }

    public static void main(String[] args) throws Exception {
        assert ManualStore.uri(app, null) == null;
        assert !SAVED.equals(copy(null, DOC));
        assert !SAVED.equals(copy(KEY, new Uri("file", null, new File("/private"))));
        assert !SAVED.equals(copy(KEY, new Uri("content", "", null)));
        active = false;
        assert !SAVED.equals(copy(KEY, DOC)) && app.opens == 0;
        active = true;
        assert SAVED.equals(copy(KEY, DOC));
        File original = linked();
        assert original.getParentFile().equals(new File(app.getNoBackupFilesDir(), "manuals"));
        assert !original.getName().contains(KEY);
        assert ManualStore.uri(app, "different-profile-game") == null;
        assert PdfRenderer.opens == 1 && PdfRenderer.live == 0 && ParcelFileDescriptor.live == 0;

        app.bytes = LIMIT + 500;
        assert copy(KEY, DOC).contains("32 MiB");
        assert app.read == LIMIT + 1 && PdfRenderer.opens == 1;
        retained(original);
        app.bytes = 0;
        String invalid = copy(KEY, DOC);
        assert !invalid.contains("private") && !invalid.equals(SAVED);
        retained(original);
        app.bytes = 1;
        assert !SAVED.equals(copy(KEY, DOC)); // PDF with no pages
        retained(original);
        app.bytes = 65536;
        app.cancelRead = true;
        assert !SAVED.equals(copy(KEY, DOC)) && app.read == 32768;
        retained(original);
        app.cancelRead = false;
        active = true;

        app.prefs.onCommit = () -> {
            assert linked().equals(original) : "uncommitted replacement exposed to the reader";
        };
        app.prefs.fail = true; // commit changed memory before indicating failure
        assert !SAVED.equals(copy(KEY, DOC));
        retained(original);
        app.prefs.onCommit = () -> {
            assert ManualStore.uri(app,KEY)!=null : "pending removal hid the previous manual";
        };
        assert !remove().equals("Game manual removed.");
        retained(original);
        app.prefs.fail = false;
        app.prefs.cancel = true; // owner changed while committing
        assert !SAVED.equals(copy(KEY, DOC));
        retained(original);
        assert !remove().equals("Game manual removed.");
        retained(original);
        active = true;
        assert !remove().equals("Game manual removed.");
        retained(original);
        active = true;
        app.prefs.cancel = false;

        app.bytes = LIMIT;
        assert SAVED.equals(copy(KEY, DOC));
        File current = linked();
        assert current.length() == LIMIT && !original.exists();
        retained(current);
        app.bytes = 100;
        lateImport(false);
        lateImport(true);
        assert original.getParentFile().list().length==0;
        assert SAVED.equals(copy(KEY,DOC));
        current = linked();
        String other = "../../another/profile";
        assert SAVED.equals(copy(other, DOC));
        File secondary = ManualStore.uri(app, other).file();
        assert secondary.getParent().equals(current.getParent()) && !secondary.equals(current);
        assert remove().equals("Game manual removed.") && !current.exists() && secondary.exists();
        assert ManualStore.uri(app, KEY) == null;
        app.prefs.values.put(KEY, "../sentinel.pdf");
        File outside = new File(app.getNoBackupFilesDir(), "sentinel.pdf");
        assert outside.createNewFile();
        assert ManualStore.uri(app, KEY) == null;
        assert remove().equals("Game manual removed.") && outside.exists();
        assert secondary.delete() && ManualStore.uri(app, other) == null;
        assert PdfRenderer.live == 0 && ParcelFileDescriptor.live == 0;
        System.out.println("ManualStore passed: limits, import, replacement, rollback, cancellation, isolation and removal");
    }
}

record Uri(String getScheme, String getAuthority, File file) {
    static Uri fromFile(File file) { return new Uri("file", null, file); }
}

class Context {
    static final int MODE_PRIVATE = 0;
    final SharedPreferences prefs = new SharedPreferences();
    int bytes = 100, opens, read;
    boolean cancelRead;
    Runnable onOpen;
    Context getApplicationContext() { return this; }
    Context getContentResolver() { return this; }
    File getNoBackupFilesDir() { return new File("private"); }
    SharedPreferences getSharedPreferences(String name, int mode) { return prefs; }
    InputStream openInputStream(Uri uri) {
        opens++;
        Runnable hook = onOpen;
        onOpen = null;
        if (hook != null) hook.run();
        read = 0;
        return new InputStream() {
            public int read() { throw new AssertionError(); }
            public int read(byte[] buffer, int offset, int length) {
                if (read == bytes) return -1;
                int count = Math.min(length, bytes - read);
                Arrays.fill(buffer, offset, offset + count, (byte)42);
                read += count;
                if (cancelRead) ManualStoreTest.active = false;
                return count;
            }
        };
    }
}

class SharedPreferences {
    final HashMap<String, String> values = new HashMap<>();
    boolean cancel, fail;
    Runnable onCommit;
    String getString(String key, String fallback) { return values.getOrDefault(key, fallback); }
    Editor edit() { return new Editor(); }
    class Editor {
        String key, value;
        Editor putString(String k, String v) { key = k; value = v; return this; }
        boolean commit() {
            if (value == null) values.remove(key);
            else values.put(key, value);
            Runnable hook = onCommit;
            onCommit = null;
            if (hook != null) hook.run();
            if (cancel) ManualStoreTest.active = false;
            return !fail;
        }
    }
}

class ParcelFileDescriptor implements AutoCloseable {
    static final int MODE_READ_ONLY = 0;
    static int live;
    final File file;
    ParcelFileDescriptor(File file) { this.file = file; live++; }
    static ParcelFileDescriptor open(File file, int mode) { return new ParcelFileDescriptor(file); }
    public void close() { live--; }
}

class PdfRenderer implements AutoCloseable {
    static int opens, live;
    final int pages;
    PdfRenderer(ParcelFileDescriptor fd) throws IOException {
        opens++;
        if (fd.file.length() == 0) throw new IOException("private provider details");
        live++;
        pages = fd.file.length() < 2 ? 0 : 1;
    }
    int getPageCount() { return pages; }
    public void close() { live--; }
}
"""
with tempfile.TemporaryDirectory() as tmp:
    path = Path(tmp) / "ManualStoreTest.java"
    path.write_text(store[:store.index("/**")] + tests + store[store.index("/**"):])
    subprocess.run(["java", "-ea", "--source", "17", str(path)], cwd=tmp, check=True)

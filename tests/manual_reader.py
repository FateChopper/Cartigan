"""Exercise actual manual jobs and bookmark logic with an offline PDF renderer double."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess

src = Path(__file__).resolve().parents[1] / 'app/src/main/java/dev/thor/home'
reader = (src / 'PlayManual.java').read_text()
job = reader[reader.index('    private static final class PageJob'):reader.index('    private final class Paper')]
finish = reader[reader.index('    private void finish('):reader.index('    // A job owns')]
rules = (src / 'ManualPage.java').read_text().split('package dev.thor.home;')[1]
host = r'''
import java.lang.ref.WeakReference;
import java.io.IOException;

class PlayManual {
    static final int GONE = 8;
    static final Queue MAIN = new Queue();
    static final Context app = new Context();
    static final class Queue {
        Runnable pending;
        boolean post(Runnable r) { pending = r; return true; }
        void flush() { Runnable r = pending; pending = null; r.run(); }
    }
    static final class Context {
        static final int MODE_PRIVATE = 0;
        Context getApplicationContext() { return this; }
        Context getContentResolver() { return this; }
        ParcelFileDescriptor openFileDescriptor(Uri uri, String access) {
            assert access.equals("r");
            return new ParcelFileDescriptor();
        }
        SharedPreferences getSharedPreferences(String name, int mode) { return prefs; }
    }
    static final class SharedPreferences {
        String value = "";
        String getString(String key, String fallback) { return value; }
        SharedPreferences edit() { return this; }
        SharedPreferences putString(String key, String v) { value = v; return this; }
        void apply() {}
    }
    static final SharedPreferences prefs = new SharedPreferences();
    record Uri(String file) {}
    static class ManualStore {
        static Uri attached = new Uri("first.pdf");
        static Uri uri(Context c, String k) { return attached; }
    }
    static final class ParcelFileDescriptor {
        static int open;
        ParcelFileDescriptor() { open++; }
        void close() { assert open-- == 1; }
    }
    static final class Bitmap {
        static int discarded;
        enum Config { ARGB_8888 }
        static Bitmap createBitmap(int w, int h, Config format) {
            assert w > 0 && h > 0 && w * h <= ManualPage.PIXELS;
            return new Bitmap();
        }
        void eraseColor(int c) {}
        void recycle() { discarded++; }
    }
    static class Color { static final int WHITE = -1; }
    static class PdfRenderer implements AutoCloseable {
        static boolean locked, damaged, cancel;
        ParcelFileDescriptor fd;
        PdfRenderer(ParcelFileDescriptor file) throws IOException {
            if (locked) throw new SecurityException();
            fd = file;
        }
        int getPageCount() { return 10; }
        Page openPage(int number) { assert number >= 0 && number < 10; return new Page(); }
        public void close() { assert !Page.open; fd.close(); }
        static final class Page implements AutoCloseable {
            static final int RENDER_MODE_FOR_DISPLAY = 1;
            static boolean open;
            Page() { assert !open; open = true; }
            int getWidth() { return 595; }
            int getHeight() { return 842; }
            void render(Bitmap b, Object clip, Object matrix, int mode) {
                if (damaged) throw new IllegalArgumentException();
                if (cancel) current.loading.cancelled = true;
            }
            public void close() { assert open; open = false; }
        }
    }
    static final PlayManual current = new PlayManual();
    Context getContext() { return app; }
    PageJob loading;
    int page, pages;
    void controls() {}
    final Widget notice = new Widget(), paper = new Widget();
    static class Widget {
        Bitmap visible;
        void setText(String s) {}
        void setVisibility(int s) {}
        void show(Bitmap b) { visible = b; }
    }

    void start(String key, int target) {
        loading = new PageJob(this, key, target);
        loading.run();
        assert ParcelFileDescriptor.open == 0 && !PdfRenderer.Page.open;
    }
    void read(String key, int target) { start(key, target); MAIN.flush(); }
    public static void main(String[] args) {
        for (int w : new int[]{1, 72, 612, 1024, 4096, Integer.MAX_VALUE})
            for (int h : new int[]{1, 792, 1024, 4096, Integer.MAX_VALUE}) {
                int[] size = ManualPage.raster(w, h);
                for (int side : size) assert side > 0 && side <= ManualPage.SIDE;
                assert size[0] * size[1] <= ManualPage.PIXELS;
            }
        try { ManualPage.index(0, 0); throw new AssertionError(); }
        catch (IllegalArgumentException expected) {}
        assert ManualPage.clamp(500, 200, 120) == 40;
        assert ManualPage.clamp(-500, 100, 300) == -200;
        assert ManualPage.clamp(500, 100, 300) == 0;
        String history = "";
        for (int i=0; i<160; i++) history = ManualPage.remember(history, "id" + i, i);
        assert history.split("\n").length == 128 && ManualPage.resume(history, "id31") == 0;
        assert ManualPage.resume(history, "id32") == 32;
        assert ManualPage.resume("id=bad", "id") == 0;
        current.read("alice", 6);
        current.read("bob", -1);
        assert current.page == 0;
        current.read("alice", -1);
        assert current.page == 6 && current.pages == 10;
        ManualStore.attached = new Uri("second.pdf");
        current.read("alice", -1);
        assert current.page == 0;
        current.read("alice", Integer.MAX_VALUE);
        assert current.page == 9;
        String saved = prefs.value;
        assert !saved.contains("alice") && !saved.contains(".pdf");
        current.start("alice", 1);
        current.loading = null;
        MAIN.flush();
        assert current.page == 9 && Bitmap.discarded == 1;
        PdfRenderer.cancel = true;
        current.start("alice", 3);
        assert MAIN.pending == null && Bitmap.discarded == 2;
        PdfRenderer.cancel = false;
        PdfRenderer.damaged = true;
        current.read("alice", 4);
        assert current.loading == null && Bitmap.discarded == 3;
        PdfRenderer.locked = true;
        current.read("bob", 2);
        ManualStore.attached = null;
        current.read("alice", 1);
        assert current.loading == null && saved.equals(prefs.value);
        System.out.println("PASS manual memory limits, pan bounds, bookmark isolation, cancellation, stale pages, damaged and unavailable files");
    }
'''
with TemporaryDirectory() as root:
    source = Path(root) / 'PlayManual.java'
    source.write_text(host.replace('class PlayManual {', rules + '\nclass PlayManual {') + job + finish + '}')
    subprocess.run(['javac','--release','17',source], check=True)
    subprocess.run(['java','-ea','-cp',root,'PlayManual'], check=True)

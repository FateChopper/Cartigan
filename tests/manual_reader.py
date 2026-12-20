"""Exercise actual manual jobs and bookmark logic with an offline PDF renderer double."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess

src = Path(__file__).resolve().parents[1] / 'app/src/main/java/dev/thor/home'
reader = (src / 'PlayManual.java').read_text()
job = reader[reader.index('    private static final class PageJob'):reader.index('    private final class Paper')]
finish = reader[reader.index('    private void finish('):reader.index('    // A job owns')]
paper = reader[reader.index('    private final class Paper'):reader.rindex('}')]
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
        int width = 600, height = 800;
        int getWidth() { return width; }
        int getHeight() { return height; }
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
    final Widget notice = new Widget();
    final Paper paper = new Paper(app);
    boolean enabled = true;
    int target = -1;
    boolean ready() { return enabled && loading == null; }
    void load(int index) { target = index; }
    void cycle() { paper.zoom(paper.nextMode(), 200, 150); }
    int dp(int n) { return n; }

    static class ViewConfiguration {
        static ViewConfiguration get(Context c) { return new ViewConfiguration(); }
        int getScaledTouchSlop() { return 8; }
        int getScaledDoubleTapSlop() { return 48; }
        static int getDoubleTapTimeout() { return 300; }
        static int getLongPressTimeout() { return 500; }
    }
    record MotionEvent(int getActionMasked, float getX, float getY, int getPointerCount,
                       long getDownTime, long getEventTime) {
        static final int ACTION_DOWN = 0, ACTION_UP = 1, ACTION_MOVE = 2, ACTION_CANCEL = 3;
    }
    static class View {
        View(Context c) {}
        int getWidth() { return 400; }
        int getHeight() { return 300; }
        void setFocusable(boolean f) {}
        void setClickable(boolean f) {}
        void setContentDescription(String s) {}
        void invalidate() {}
        protected void onSizeChanged(int w, int h, int a, int b) {}
        protected void onDraw(Canvas c) {}
        public boolean performClick() { return false; }
        public boolean onTouchEvent(MotionEvent e) { return false; }
    }
    static class RectF {
        float left, top, w, h;
        void set(float l, float t, float r, float b) { left = l; top = t; w = r - l; h = b - t; }
        void offsetTo(float x, float y) { left = x; top = y; }
        float width() { return w; }
        float height() { return h; }
        boolean isEmpty() { return w <= 0 || h <= 0; }
        boolean contains(float x, float y) { return x >= left && x < left+w && y >= top && y < top+h; }
    }
    static class Canvas { void drawBitmap(Bitmap bmp, Object clip, RectF r, Paint p) {} }
    static class Paint { static final int FILTER_BITMAP_FLAG = 2; Paint(int f) {} }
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
    long time = 0;
    void touch(int phase, int x, int y, int fingers, int elapsed) {
        if (phase == 0) time += elapsed;
        paper.onTouchEvent(new MotionEvent(phase, x, y, fingers, time, time + (phase == 0 ? 0 : elapsed)));
    }
    void drag(int x, int y, int dx, int dy) {
        touch(0, x, y, 1, 120);
        touch(1, x + dx, y + dy, 1, 60);
    }
    void gestures() {
        page = 3;
        pages = 10;
        Bitmap portrait = new Bitmap();
        paper.show(portrait);
        assert paper.nextMode() == 1;
        drag(200,150,-48,0);
        assert target == 4;
        drag(200,150,48,0);
        assert target == 2;
        target = -1;
        drag(200,150,47,0);
        drag(200,150,110,120);
        touch(0,200,150,1,120);
        touch(2,200,180,1,10);
        touch(1,50,180,1,70);
        touch(0,200,150,1,120);
        touch(2,200,150,2,10);
        touch(1,50,150,1,70);
        touch(0,200,150,1,120);
        touch(3,200,150,1,10);
        touch(1,50,150,1,70);
        assert target == -1 && paper.mode == 0;
        page = 0;
        drag(200,150,100,0);
        page = pages - 1;
        drag(200,150,-100,0);
        assert target == -1;
        page = 1;
        drag(150,100,0,0);
        assert paper.mode == 0;
        drag(150,100,0,0);
        assert paper.mode == 2 && paper.rect.width() == 800;
        // At fit, paper starts at 87.5. Double tapping x=150 centers that printed point.
        assert Math.abs(paper.rect.left + 22.222f) < .01f;
        drag(200,150,-700,-1100);
        assert paper.rect.left == -400 && target == -1;
        drag(200,150,700,1100);
        assert paper.rect.left == 0 && paper.rect.top == 0 && target == -1;
        touch(0,200,150,1,120);
        touch(2,160,110,2,10);
        touch(1,80,50,1,70);
        assert paper.rect.left == 0 && paper.rect.top == 0;
        drag(180,100,0,0);
        time += 600;
        drag(180,100,0,0);
        assert paper.mode == 2;
        drag(180,100,0,0);
        assert paper.mode == 0;
        drag(200,150,0,0);
        paper.show(portrait);
        drag(200,150,0,0);
        assert paper.mode == 0;
        paper.performClick();
        assert paper.mode == 1;
        drag(200,150,-100,-60);
        assert target == -1 && paper.rect.top == -60;
        enabled = false;
        drag(200,150,-100,-60);
        assert paper.rect.top == -60;
        enabled = true;
        paper.mode = 0;
        Bitmap landscape = new Bitmap();
        landscape.width = 1400;
        paper.show(landscape);
        assert paper.nextMode() == 2;
        System.out.println("PASS fitted swipes, zoom focus, drag isolation, edge limits, disabled taps, cancellation and width selection");
    }
    public static void main(String[] args) {
        current.gestures();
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
        assert current.page == 4 && current.pages == 10 && saved.equals(prefs.value);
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
    source.write_text(host.replace('class PlayManual {', rules + '\nclass PlayManual {') + job + finish + paper + '}')
    subprocess.run(['javac','--release','17',source], check=True)
    subprocess.run(['java','-ea','-cp',root,'PlayManual'], check=True)

package dev.thor.home;

import android.app.Activity;
import android.app.Instrumentation;
import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.pdf.PdfDocument;
import android.net.Uri;
import android.os.Build;
import android.os.Looper;
import android.os.SystemClock;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewGroup;
import android.widget.TextView;

import java.io.File;
import java.io.FileOutputStream;
import java.util.UUID;
import java.util.concurrent.Callable;
import java.util.concurrent.FutureTask;
import java.util.concurrent.TimeUnit;

/** Instrumentation worker only. No picker, media permission, or external files. */
public final class ManualProbe {
    private final Activity activity;
    private final String key = "probe-" + UUID.randomUUID();
    private PlayManual reader;
    private View paper, previous, next;
    private TextView count, zoom;

    private ManualProbe(Activity activity) { this.activity = activity; }

    public static void run(Instrumentation runner, Activity activity) throws Exception {
        check(Looper.myLooper() != Looper.getMainLooper(), "Run off the UI thread");
        check(Build.VERSION.SDK_INT == 35 && ("ranchu".equals(Build.HARDWARE)
                || "goldfish".equals(Build.HARDWARE)), "Requires an isolated API 35 emulator");
        check(activity.getPackageName().equals(runner.getTargetContext().getPackageName()),
                "Manual probe requires the target activity");
        new ManualProbe(activity).exercise(runner.getTargetContext());
    }

    private void exercise(Context app) throws Exception {
        SharedPreferences index = app.getSharedPreferences("cartigan_manuals", Context.MODE_PRIVATE);
        SharedPreferences history = app.getSharedPreferences("cartigan_manual_pages", Context.MODE_PRIVATE);
        check(index.getAll().isEmpty() && !history.contains("positions"), "Requires empty manual storage");
        File folder = new File(app.getNoBackupFilesDir(), "manuals");
        boolean madeFolder = folder.mkdir();
        File file = new File(folder, UUID.randomUUID() + ".pdf");
        check(file.createNewFile(), "Could not reserve a private PDF");
        try {
            writeFixture(file);
            // Seed the local index directly. The system Files picker is outside this probe.
            check(index.edit().putString(key, file.getName()).commit(), "Manual index write failed");
            check(Uri.fromFile(file).equals(ManualStore.uri(app, key)), "Manual lookup failed");
            ui(() -> {
                reader = new PlayManual(activity, () -> true, () -> reader.close());
                ViewGroup content = activity.findViewById(android.R.id.content);
                content.addView(reader, -1, -1);
                zoom = (TextView) ((ViewGroup) reader.getChildAt(0)).getChildAt(2);
                paper = ((ViewGroup) reader.getChildAt(1)).getChildAt(0);
                ViewGroup footer = (ViewGroup) reader.getChildAt(2);
                previous = footer.getChildAt(0);
                count = (TextView) footer.getChildAt(1);
                next = footer.getChildAt(2);
                reader.open(key, Color.CYAN, false);
                return null;
            });
            awaitPage(1, Color.RED);
            ui(() -> {
                doubleTap();
                check("Fit".contentEquals(zoom.getText()), "Double tap did not zoom");
                stroke(.75f, .25f);
                // Panning a 2× page reveals the right stripe without turning the page.
                expectColor(Color.GREEN);
                doubleTap();
                expectColor(Color.RED);
                stroke(.75f, .25f);
                return null;
            });
            awaitPage(2, Color.BLUE);
            ui(() -> {
                reader.close();
                reader.open(key, Color.CYAN, true);
                return null;
            });
            awaitPage(2, Color.BLUE);
            ui(previous::performClick);
            awaitPage(1, Color.RED);
        } finally {
            try {
                ui(() -> {
                    if (reader != null) {
                        reader.close();
                        if (reader.getParent() instanceof ViewGroup)
                            ((ViewGroup) reader.getParent()).removeView(reader);
                    }
                    return null;
                });
            } finally {
                new ManualStore(app).remove(key, () -> true);
                boolean removed = !index.contains(key) && !file.exists();
                if (index.contains(key)) index.edit().remove(key).commit();
                if (file.exists()) file.delete();
                if (madeFolder) folder.delete();
                check(history.edit().remove("positions").commit(), "Bookmark cleanup failed");
                check(removed, "Manual removal failed");
            }
        }
    }

    private static void writeFixture(File file) throws Exception {
        PdfDocument pdf = new PdfDocument();
        try (FileOutputStream out = new FileOutputStream(file)) {
            PdfDocument.Page first = pdf.startPage(new PdfDocument.PageInfo.Builder(300, 420, 1).create());
            first.getCanvas().drawColor(Color.RED);
            Paint stripe = new Paint();
            stripe.setColor(Color.GREEN);
            first.getCanvas().drawRect(195, 0, 300, 420, stripe);
            pdf.finishPage(first);
            PdfDocument.Page second = pdf.startPage(new PdfDocument.PageInfo.Builder(300, 420, 2).create());
            second.getCanvas().drawColor(Color.BLUE);
            pdf.finishPage(second);
            pdf.writeTo(out);
        } finally { pdf.close(); }
    }

    private void awaitPage(int page, int color) throws Exception {
        long deadline = SystemClock.uptimeMillis() + 8000;
        while (SystemClock.uptimeMillis() < deadline) {
            if (ui(() -> {
                if (!paper.isShown() || paper.getWidth() == 0 || paper.getHeight() == 0
                        || !(page + " / 2").contentEquals(count.getText())) return false;
                check(previous.isEnabled() == (page == 2) && next.isEnabled() == (page == 1),
                        "Incorrect page controls on page " + page);
                expectColor(color);
                return true;
            })) return;
            Thread.sleep(40);
        }
        throw new AssertionError("Timed out waiting for manual page " + page);
    }

    // Inspect the actual reader drawing, not just the footer or a separately rendered PDF.
    private void expectColor(int expected) {
        Bitmap sample = Bitmap.createBitmap(3, 3, Bitmap.Config.ARGB_8888);
        try {
            Canvas canvas = new Canvas(sample);
            canvas.translate(1.5f - paper.getWidth() / 2f, 1.5f - paper.getHeight() / 2f);
            paper.draw(canvas);
            int actual = sample.getPixel(1, 1);
            check(Color.alpha(actual) == 255 && Math.abs(Color.red(actual) - Color.red(expected)) < 20
                    && Math.abs(Color.green(actual) - Color.green(expected)) < 20
                    && Math.abs(Color.blue(actual) - Color.blue(expected)) < 20,
                    "Expected PDF pixel " + Integer.toHexString(expected) + ", got " + Integer.toHexString(actual));
        } finally { sample.recycle(); }
    }

    private void doubleTap() {
        stroke(.5f, .5f);
        stroke(.5f, .5f);
    }

    private void stroke(float from, float to) {
        long down = SystemClock.uptimeMillis();
        touch(down, MotionEvent.ACTION_DOWN, from);
        if (from != to) touch(down, MotionEvent.ACTION_MOVE, to);
        touch(down, MotionEvent.ACTION_UP, to);
    }

    private void touch(long down, int action, float x) {
        MotionEvent event = MotionEvent.obtain(down, SystemClock.uptimeMillis(), action,
                x * paper.getWidth(), paper.getHeight() * .5f, 0);
        try { check(paper.dispatchTouchEvent(event), "Manual rejected touch " + action); }
        finally { event.recycle(); }
    }

    private <T> T ui(Callable<T> work) throws Exception {
        FutureTask<T> task = new FutureTask<>(work);
        activity.runOnUiThread(task);
        try { return task.get(5, TimeUnit.SECONDS); }
        finally { task.cancel(false); }
    }

    private static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }
}

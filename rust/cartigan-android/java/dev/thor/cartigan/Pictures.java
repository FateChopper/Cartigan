package dev.thor.cartigan;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.ImageDecoder;
import android.graphics.drawable.Drawable;
import android.graphics.pdf.PdfRenderer;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.util.Size;
import java.io.IOException;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicInteger;
import org.json.JSONException;
import org.json.JSONObject;

/** Decodes the pictures that Rust asks for, on two background threads. */
final class Pictures {
    private static final int THREADS = 2;
    private final Context context;
    private final Runnable changed;
    private final AtomicInteger working = new AtomicInteger();
    private final ExecutorService threads = Executors.newFixedThreadPool(THREADS, task -> {
        Thread thread = new Thread(task, "pictures");
        thread.setPriority(Thread.MIN_PRIORITY + 1);
        return thread;
    });

    Pictures(Context context, Runnable changed) {
        this.context = context.getApplicationContext();
        this.changed = changed;
    }

    /** Call after every frame, because drawing is what asks for pictures. */
    void kick() {
        while (true) {
            int count = working.get();
            if (count >= THREADS) return;
            if (working.compareAndSet(count, count + 1)) break;
        }
        if (threads.isShutdown()) return;
        threads.execute(() -> {
            boolean any = false;
            try {
                for (String row; !threads.isShutdown() && (row = Native.nextPicture()) != null; any = true) {
                    load(row);
                    changed.run();
                }
            } finally {
                working.decrementAndGet();
            }
            if (any) changed.run();
        });
    }

    /** Call on the main thread, like the last {@link #kick}. A picture that is being read is finished. */
    void close() { threads.shutdown(); }

    /** Only one picture for the upper screen at a time, because a large one takes 35 MB on its way. */
    private final Object large = new Object();

    private void load(String row) {
        if (height(row) > 600) {
            synchronized (large) { read(row); }
        } else {
            read(row);
        }
    }

    private static int height(String row) {
        try {
            return new JSONObject(row).getInt("height");
        } catch (JSONException unreadable) {
            return 0;
        }
    }

    private void read(String row) {
        String key = "";
        try {
            JSONObject request = new JSONObject(row);
            key = request.getString("key");
            int width = request.getInt("width"), height = request.getInt("height");
            String uri = request.getString("uri");
            Bitmap picture = switch (request.getString("kind")) {
                case "app" -> icon(uri, width);
                case "guest" -> Players.picture(Integer.parseInt(uri), width);
                case "song" -> cover(uri, request.getInt("page") == 1, width);
                case "page" -> page(Uri.parse(uri), request.getInt("page"), width, height);
                default -> image(Uri.parse(uri), width, height);
            };
            int w = picture.getWidth(), h = picture.getHeight();
            int[] colors = new int[w * h];
            picture.getPixels(colors, 0, w, 0, 0, w, h);
            picture.recycle();
            byte[] pixels = new byte[colors.length * 4];
            for (int i = 0, at = 0; i < colors.length; i++) {
                int color = colors[i];
                pixels[at++] = (byte) (color >> 16);
                pixels[at++] = (byte) (color >> 8);
                pixels[at++] = (byte) color;
                pixels[at++] = (byte) (color >>> 24);
            }
            Native.putPicture(key, w, h, pixels);
        } catch (IOException | JSONException | RuntimeException | OutOfMemoryError unreadable) {
            Native.putPicture(key, 0, 0, null);
        }
    }

    /** The largest size with the same shape that fits. Never enlarges. */
    private static Size fit(int w, int h, int maxWidth, int maxHeight) {
        double scale = Math.min(1, Math.min((double) maxWidth / w, (double) maxHeight / h));
        return new Size(Math.max(1, (int) (w * scale)), Math.max(1, (int) (h * scale)));
    }

    private static final java.util.concurrent.Semaphore SHRINKING = new java.util.concurrent.Semaphore(3);

    /** Bytes of pictures other than covers, and of videos, or -1 before they are counted. */
    private static final long[] USED = {-1, -1};

    /** Whether all files of a kind stay within their room with this one. Then it counts from now on. */
    private static synchronized boolean fits(java.io.File file, long size, long room) {
        int kind = file.getName().endsWith(".mp4") ? 1 : 0;
        // Rust removes files too, so a full room is counted again.
        if (USED[kind] < 0 || USED[kind] + size > room) {
            long used = 0;
            java.io.File[] all = file.getParentFile().listFiles((folder, name) ->
                    name.startsWith("more-") && name.endsWith(kind == 1 ? ".mp4" : ".webp"));
            if (all != null) for (java.io.File one : all) used += one.length();
            USED[kind] = used;
        }
        if (USED[kind] + size > room) return false;
        USED[kind] += size;
        return true;
    }

    /**
     * Shrinks a downloaded picture to what the upper screen can show. Returns an HTTP status for it.
     * Without a limit, `room` is 0. That is always so for covers.
     */
    static int keep(byte[] bytes, java.io.File file, long room) {
        boolean cover = !file.getName().startsWith("more-");
        // Many come in at once, and each one takes megabytes and a core while it is made smaller.
        SHRINKING.acquireUninterruptibly();
        try {
            return shrink(bytes, file, room, cover);
        } finally {
            SHRINKING.release();
        }
    }

    private static int shrink(byte[] bytes, java.io.File file, long room, boolean cover) {
        Bitmap picture;
        try {
            picture = ImageDecoder.decodeBitmap(ImageDecoder.createSource(java.nio.ByteBuffer.wrap(bytes)),
                    (decoder, info, source) -> {
                        Size size = fit(info.getSize().getWidth(), info.getSize().getHeight(), 1408, 2048);
                        decoder.setTargetSize(size.getWidth(), size.getHeight());
                        decoder.setAllocator(ImageDecoder.ALLOCATOR_SOFTWARE);
                    });
        } catch (IOException | RuntimeException unreadable) {
            return 415;
        }
        java.io.File part = new java.io.File(file.getPath() + ".part");
        boolean written = false;
        try (java.io.FileOutputStream out = new java.io.FileOutputStream(part)) {
            written = picture.compress(Bitmap.CompressFormat.WEBP_LOSSY, cover ? 96 : 88, out);
        } catch (IOException full) {
            // Below.
        }
        picture.recycle();
        if (!cover && room == 0) {
            // A limit that is set later counts these too.
            synchronized (Pictures.class) {
                USED[0] = -1;
            }
        }
        if (written && room > 0 && !fits(file, part.length(), room)) {
            part.delete();
            return 409;
        }
        if (written && part.renameTo(file)) return 200;
        part.delete();
        return 507;
    }

    /**
     * Saves a picture as wallpaper, just large enough to fill a screen of this size. Returns the name
     * that it got in the folder, or null if it can't be read or saved.
     */
    static String paper(ImageDecoder.Source from, java.io.File folder, int width, int height) {
        SHRINKING.acquireUninterruptibly();
        Bitmap picture = null;
        try {
            picture = ImageDecoder.decodeBitmap(from, (decoder, info, source) -> {
                int w = info.getSize().getWidth(), h = info.getSize().getHeight();
                double scale = Math.min(1, Math.max((double) width / w, (double) height / h));
                scale = Math.min(scale, (double) MAX_PAPER / Math.max(w, h));
                decoder.setTargetSize(Math.max(1, (int) Math.round(w * scale)), Math.max(1, (int) Math.round(h * scale)));
                decoder.setAllocator(ImageDecoder.ALLOCATOR_SOFTWARE);
            });
            String name = "paper-" + Long.toString(System.currentTimeMillis(), 36) + "-"
                    + Integer.toString(PAPERS.incrementAndGet(), 36) + ".webp";
            java.io.File part = new java.io.File(folder, name + ".part");
            boolean written;
            try (java.io.FileOutputStream out = new java.io.FileOutputStream(part)) {
                written = picture.compress(Bitmap.CompressFormat.WEBP_LOSSY, 96, out);
            } catch (IOException full) {
                written = false;
            }
            if (written && part.renameTo(new java.io.File(folder, name))) return name;
            part.delete();
            return null;
        } catch (IOException | RuntimeException | OutOfMemoryError unreadable) {
            return null;
        } finally {
            if (picture != null) picture.recycle();
            SHRINKING.release();
        }
    }

    /** The same as MOST in paper.rs. */
    private static final int MAX_PAPER = 4096;
    private static final AtomicInteger PAPERS = new AtomicInteger();

    /** Writes a video as it is, if all of them together stay within `room` bytes. */
    static int keepFilm(byte[] bytes, java.io.File file, long room) {
        // Every file of this kind starts with a box called "ftyp".
        if (bytes.length < 12 || bytes[4] != 'f' || bytes[5] != 't' || bytes[6] != 'y' || bytes[7] != 'p') return 415;
        // Not 413, which says that one file is too large.
        if (!fits(file, bytes.length, room)) return 409;
        java.io.File part = new java.io.File(file.getPath() + ".part");
        boolean written = false;
        try (java.io.FileOutputStream out = new java.io.FileOutputStream(part)) {
            out.write(bytes);
            written = true;
        } catch (IOException full) {
            // Below.
        }
        if (written && part.renameTo(file)) return 200;
        part.delete();
        return 507;
    }

    private Bitmap image(Uri uri, int width, int height) throws IOException {
        return ImageDecoder.decodeBitmap(ImageDecoder.createSource(context.getContentResolver(), uri),
                (decoder, info, source) -> {
                    Size size = fit(info.getSize().getWidth(), info.getSize().getHeight(), width, height);
                    decoder.setTargetSize(size.getWidth(), size.getHeight());
                    decoder.setAllocator(ImageDecoder.ALLOCATOR_SOFTWARE);
                });
    }

    /** The square middle of a picture, or of the one inside a music file. */
    private Bitmap cover(String uri, boolean inside, int side) throws IOException {
        ImageDecoder.Source from;
        if (inside) {
            try (android.media.MediaMetadataRetriever file = new android.media.MediaMetadataRetriever()) {
                file.setDataSource(context, Uri.parse(uri));
                byte[] picture = file.getEmbeddedPicture();
                if (picture == null) throw new IOException("No cover");
                from = ImageDecoder.createSource(java.nio.ByteBuffer.wrap(picture));
            }
        } else {
            from = ImageDecoder.createSource(context.getContentResolver(), Uri.parse(uri));
        }
        return ImageDecoder.decodeBitmap(from, (decoder, info, source) -> {
            int w = info.getSize().getWidth(), h = info.getSize().getHeight();
            double scale = Math.min(1, (double) side / Math.min(w, h));
            int wide = Math.max(1, (int) Math.round(w * scale)), high = Math.max(1, (int) Math.round(h * scale));
            int edge = Math.min(side, Math.min(wide, high)), left = (wide - edge) / 2, top = (high - edge) / 2;
            decoder.setTargetSize(wide, high);
            decoder.setCrop(new android.graphics.Rect(left, top, left + edge, top + edge));
            decoder.setAllocator(ImageDecoder.ALLOCATOR_SOFTWARE);
        });
    }

    private Bitmap icon(String name, int side) throws IOException {
        try {
            Drawable icon = context.getPackageManager().getApplicationIcon(name);
            Bitmap picture = Bitmap.createBitmap(side, side, Bitmap.Config.ARGB_8888);
            icon.setBounds(0, 0, side, side);
            icon.draw(new Canvas(picture));
            return picture;
        } catch (android.content.pm.PackageManager.NameNotFoundException gone) {
            throw new IOException(gone);
        }
    }

    private Bitmap page(Uri uri, int number, int width, int height) throws IOException {
        try (ParcelFileDescriptor file = context.getContentResolver().openFileDescriptor(uri, "r")) {
            if (file == null) throw new IOException("No file");
            try (PdfRenderer manual = new PdfRenderer(file); PdfRenderer.Page page = manual.openPage(number)) {
                // Pages have no pixel size of their own, so they fill the space.
                double scale = Math.min((double) width / page.getWidth(), (double) height / page.getHeight());
                Bitmap picture = Bitmap.createBitmap(Math.max(1, (int) (page.getWidth() * scale)),
                        Math.max(1, (int) (page.getHeight() * scale)), Bitmap.Config.ARGB_8888);
                picture.eraseColor(Color.WHITE);
                page.render(picture, null, null, PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY);
                return picture;
            }
        }
    }

    /** Number of pages, or 0 if the manual can't be opened. */
    int pages(String uri) {
        try (ParcelFileDescriptor file = context.getContentResolver().openFileDescriptor(Uri.parse(uri), "r")) {
            if (file == null) return 0;
            try (PdfRenderer manual = new PdfRenderer(file)) {
                return manual.getPageCount();
            }
        } catch (IOException | RuntimeException unreadable) {
            return 0;
        }
    }
}

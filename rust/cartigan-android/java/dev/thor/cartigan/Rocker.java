package dev.thor.cartigan;

import android.accessibilityservice.AccessibilityService;
import android.annotation.SuppressLint;
import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.PixelFormat;
import android.graphics.Point;
import android.graphics.RectF;
import android.hardware.camera2.CameraManager;
import android.media.AudioAttributes;
import android.media.AudioDeviceInfo;
import android.media.AudioManager;
import android.media.AudioPlaybackConfiguration;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.util.SparseIntArray;
import android.view.Choreographer;
import android.view.Display;
import android.view.DisplayCutout;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.View;
import android.view.WindowManager;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/**
 * The volume buttons while another app is in front. The service of the AYN button sees them first, so
 * Cartigan's own slider can show there in place of Android's. It is the bar of mixer.rs once more. Its
 * window takes no touches and no buttons, is as small as the bar, and is only there while it shows.
 * Whenever Android or an app has a use of its own for the buttons, they get them as always, and a step
 * that Android refuses is asked for once more with Android's slider, which says why.
 * Everything here runs on the main thread, but for drawing the pieces.
 */
final class Rocker {
    /** Whose press it is, from its start to its end. */
    private static final int THEIRS = 1, OURS = 2, HOME = 3;
    /** Android waits this many milliseconds for an answer, and before that 150 for a screenshot. Then the app gets the press after all. */
    private static final int LATE = 650;
    /** Milliseconds until a volume that didn't move at once has really not moved. */
    private static final int DOUBT = 120;

    private static final Handler main = new Handler(Looper.getMainLooper());
    private static final SparseIntArray owners = new SparseIntArray();
    /** The app that Cartigan opened last, until Cartigan is back. */
    private static String front;
    /** How loud it was before it was muted, here or in the quick menu, until it moves by hand. */
    private static int before;

    private static AccessibilityService service;
    private static AudioManager audio;
    private static HomeActivity home;
    /** The cameras that some app uses now. The volume buttons are their shutter. */
    private static final Set<String> cameras = new HashSet<>();
    private static final CameraManager.AvailabilityCallback shutters = new CameraManager.AvailabilityCallback() {
        @Override public void onCameraAvailable(String camera) { cameras.remove(camera); }
        @Override public void onCameraUnavailable(String camera) { cameras.add(camera); }
    };

    /** The button that is held, 1 or -1, and how often it went on by itself. */
    private static int held, steps;
    private static final Runnable again = Rocker::goOn;

    private Rocker() {}

    static void start(AccessibilityService own) {
        service = own;
        audio = own.getSystemService(AudioManager.class);
        cameras.clear();
        try {
            own.getSystemService(CameraManager.class).registerAvailabilityCallback(shutters, main);
        } catch (RuntimeException none) {
            // Then there is no camera to leave them to.
        }
        prepare();
    }

    static void stop() {
        if (service == null) return;
        letGo();
        Bar.drop();
        owners.clear();
        try {
            service.getSystemService(CameraManager.class).unregisterAvailabilityCallback(shutters);
        } catch (RuntimeException none) {
            // It never started.
        }
        service = null;
    }

    /** The screens went off. Nobody may hear of the button coming up any more, so a held one ends here. */
    static void asleep() {
        letGo();
        Bar.drop();
    }

    static void unwatch(HomeActivity activity) {
        if (home == activity) home = null;
    }

    /** Cartigan opened an app or a game, or is back with null. */
    static void opened(String app) { front = app; }

    /** Draws the pieces ahead of the first press, and again after the theme changed. */
    static void prepare() {
        if (service != null) Bar.dress(service);
    }

    /** A button, before any app hears of it. Returns true if it belongs here. */
    static boolean press(HomeActivity activity, KeyEvent event) {
        int code = event.getKeyCode(), way = switch (code) {
            case KeyEvent.KEYCODE_VOLUME_UP -> 1;
            case KeyEvent.KEYCODE_VOLUME_DOWN -> -1;
            case KeyEvent.KEYCODE_VOLUME_MUTE -> 0;
            default -> 2;
        };
        if (way == 2 || service == null) return false;
        boolean down = event.getAction() == KeyEvent.ACTION_DOWN;
        if (down && event.getRepeatCount() == 0) {
            // Android already gave a press that waited too long to the app, so it must not count twice.
            boolean late = SystemClock.uptimeMillis() - event.getEventTime() > LATE;
            owners.put(code, late ? THEIRS : owner(activity));
        }
        int owner = owners.get(code, THEIRS);
        if (!down) owners.delete(code);
        if (owner == THEIRS) return false;
        if (owner == HOME) {
            // Another app has the buttons, but the upper screen is Cartigan's, with its own bar.
            if (activity != null) activity.volume(event);
        } else if (!down) {
            if (held == way) letGo();
        } else if (event.getRepeatCount() == 0) {
            home = activity;
            // Android waits for the answer, so the work comes after it.
            main.post(() -> begin(way));
            held = way;
        }
        return true;
    }

    private static int owner(HomeActivity activity) {
        if (!QuickMenu.isOpen()) {
            // In front, Cartigan gets them like any app.
            if (activity != null && activity.hasWindowFocus()) return THEIRS;
        }
        Look look = Bar.dress(service);
        if (!look.everywhere || front != null && look.apart.contains(front) || isTaken()) return THEIRS;
        return activity != null && !QuickMenu.isOpen() && activity.showsAbove() ? HOME : OURS;
    }

    /** Whether the buttons mean something else right now, or Android's own volume is somewhere else. */
    private static boolean isTaken() {
        if (!cameras.isEmpty() || Players.isElsewhere()) return true;
        try {
            // Calls, and whatever rings.
            if (audio.getMode() != AudioManager.MODE_NORMAL || audio.isVolumeFixed()) return true;
            for (AudioPlaybackConfiguration each : audio.getActivePlaybackConfigurations()) {
                switch (each.getAudioAttributes().getUsage()) {
                    case AudioAttributes.USAGE_ALARM, AudioAttributes.USAGE_NOTIFICATION_RINGTONE, AudioAttributes.USAGE_VOICE_COMMUNICATION,
                            AudioAttributes.USAGE_ASSISTANCE_ACCESSIBILITY, AudioAttributes.USAGE_ASSISTANT -> {
                        return true;
                    }
                    default -> { }
                }
            }
            // A TV has a volume of its own, and only Android can reach it.
            for (AudioDeviceInfo device : audio.getDevices(AudioManager.GET_DEVICES_OUTPUTS)) {
                int type = device.getType();
                if (type == AudioDeviceInfo.TYPE_HDMI || type == AudioDeviceInfo.TYPE_HDMI_ARC || type == AudioDeviceInfo.TYPE_HDMI_EARC) return true;
            }
        } catch (RuntimeException unknown) {
            return true;
        }
        return false;
    }

    // Steps -------------------------------------------------------------------------------------

    private static void begin(int way) {
        if (service == null) return;
        main.removeCallbacks(again);
        steps = 0;
        if (way == 0) {
            float was = share(audio);
            mute(audio);
            show(was, false);
        } else if (step(way) && held == way) {
            main.postDelayed(again, Math.round(1000 * Glide.pause(0)));
        }
    }

    private static void goOn() {
        if (held == 0 || service == null || !step(held)) return;
        main.postDelayed(again, Math.round(1000 * Glide.pause(++steps)));
    }

    private static void letGo() {
        held = 0;
        main.removeCallbacks(again);
    }

    /** One step. Returns whether a held button goes on. */
    private static boolean step(int way) {
        float was = share(audio);
        int own = level(), least = audio.getStreamMinVolume(AudioManager.STREAM_MUSIC), most = audio.getStreamMaxVolume(AudioManager.STREAM_MUSIC);
        if (way > 0 ? own >= most : own <= least) {
            show(was, true);
            return false;
        }
        if (!adjust(way, 0)) return false;
        if (level() != own) {
            show(was, false);
            return true;
        }
        main.postDelayed(() -> {
            if (service == null) return;
            if (level() != own) {
                show(was, false);
                if (held == way) goOn();
                return;
            }
            // Such as the question whether headphones may get this loud, or Do Not Disturb.
            Bar.leave();
            adjust(way, AudioManager.FLAG_SHOW_UI);
        }, DOUBT);
        return false;
    }

    private static boolean adjust(int way, int flags) {
        try {
            if (way != 0) forget();
            audio.adjustStreamVolume(AudioManager.STREAM_MUSIC, way > 0 ? AudioManager.ADJUST_RAISE : way < 0 ? AudioManager.ADJUST_LOWER : AudioManager.ADJUST_SAME, flags);
            return true;
        } catch (RuntimeException refused) {
            return false;
        }
    }

    private static int level() { return audio.getStreamVolume(AudioManager.STREAM_MUSIC); }

    /** Silent, or as loud as before. */
    static void mute(AudioManager audio) {
        int now = audio.getStreamVolume(AudioManager.STREAM_MUSIC);
        // Whoever turned it all the way down didn't ask for what it was once, so then it is a fifth.
        int to = now > 0 ? 0 : before > 0 ? before : Math.max(1, Math.round(0.2f * audio.getStreamMaxVolume(AudioManager.STREAM_MUSIC)));
        before = now;
        try {
            audio.setStreamVolume(AudioManager.STREAM_MUSIC, to, 0);
        } catch (SecurityException quiet) {
            // Do Not Disturb keeps it.
        }
    }

    /** The volume moved by hand, so what it was before it was muted no longer counts. */
    static void forget() { before = 0; }

    /** From 0 to 1, as `loudness` in mixer.rs. */
    static float share(AudioManager audio) {
        int least = audio.getStreamMinVolume(AudioManager.STREAM_MUSIC), most = audio.getStreamMaxVolume(AudioManager.STREAM_MUSIC);
        return Shapes.clamp((audio.getStreamVolume(AudioManager.STREAM_MUSIC) - least) / (float) Math.max(1, most - least), 0, 1);
    }

    /** Whichever slider is on the screen shows the press. `was` is where it comes from, and `past` a press beyond the end. */
    private static void show(float was, boolean past) {
        // The one of the quick menu is the same, so there is no second one.
        if (QuickMenu.stepped(past)) return;
        if (Bar.show(service, was, share(audio), past)) {
            // Beside a game, Cartigan's lower screen would show it once more.
            if (home != null) home.volumeAbove();
        } else adjust(0, AudioManager.FLAG_SHOW_UI);
    }

    /** The bar itself. */
    @SuppressLint("ViewConstructor")
    static final class Bar extends View implements Choreographer.FrameCallback {
        /** Units of the bar, how far below the edge it rests, and the room for its shadow, as in mixer.rs. */
        private static final float WIDE = 262, HIGH = 42, REST = 42, ROOM = 15;
        /** Seconds that it stays after the last press, and that it takes to come and to go. */
        private static final double STAYS = 1.7, COMES = 0.24, GOES = 0.22;
        private static final ExecutorService work = Executors.newSingleThreadExecutor();

        /** What it is made of. Drawn once for each theme and size. */
        private record Pieces(Slider slider, Bitmap plate, Bitmap shadow) {}

        private static Look look;
        private static Pieces pieces;
        /** For which theme and size the pieces are, or are being made. */
        private static String made = "";
        private static Bar open;

        private final float u, top;
        private final Glide share;
        private final boolean still;
        private final Point size;
        private double since, last;
        private double frame;
        private boolean runs;
        private final Runnable wake = this::run;

        /** How Cartigan looks now. Makes the pieces for the upper screen if they don't fit any more. */
        static Look dress(AccessibilityService service) {
            if (look == null || Look.stamp(service) != look.stamp) look = new Look(service);
            List<Display> screens = Displays.own(service);
            if (!screens.isEmpty()) make(look, unit(screens));
            return look;
        }

        /** Pixels in a unit of the bar. The upper screen is further away, so there it is larger. */
        private static float unit(List<Display> screens) {
            Point size = size(screens.get(0));
            return 1.25f * Glide.unit(size.x, size.y, screens.size() < 2);
        }

        private static Point size(Display display) {
            Point size = new Point();
            display.getRealSize(size);
            return size;
        }

        private static void make(Look look, float u) {
            String wanted = look.stamp + " " + u;
            if (wanted.equals(made)) return;
            made = wanted;
            pieces = null;
            work.execute(() -> {
                int wide = (int) Math.ceil((WIDE + 2 * ROOM) * u), high = (int) Math.ceil((HIGH + 2 * ROOM) * u);
                float x = ROOM * u, w = WIDE * u, h = HIGH * u;
                Shapes shapes = new Shapes(look, u / 1.25f, wide, high);
                shapes.soft(x, x + 3 * u, w, h, h / 2, 9 * u, Color.BLACK, 0.26f);
                Bitmap shadow = shapes.picture();
                shapes = new Shapes(look, u / 1.25f, wide, high);
                shapes.glass(u, x, x, w, h, h / 2, look.panel);
                Pieces ready = new Pieces(new Slider(look, 0.86f * u, (WIDE - 112) * u, 10 * u), shapes.picture(), shadow);
                main.post(() -> {
                    if (!wanted.equals(made)) return;
                    pieces = ready;
                    if (open == null) return;
                    // Nothing was seen of it yet.
                    open.since = Slider.now();
                    open.run();
                });
            });
        }

        /** Returns false if Android lets no window in. */
        static boolean show(AccessibilityService service, float was, float share, boolean past) {
            double now = Slider.now();
            Look look = dress(service);
            List<Display> screens = Displays.own(service);
            if (screens.isEmpty()) return false;
            Display on = screens.get(0);
            float u = unit(screens);
            boolean stays = open != null && open.look() == look && open.u == u && open.size.equals(size(on)) && now - open.last < STAYS;
            if (!stays) {
                float from = open == null ? was : open.share.at(now);
                drop();
                Bar bar = new Bar(service.createDisplayContext(on), on, u, from);
                if (!bar.place()) return false;
                open = bar;
                bar.since = now;
            }
            open.share.go(share, now);
            open.share.press(past, now);
            open.last = now;
            open.run();
            return true;
        }

        private final Look own = look;
        private Look look() { return own; }

        private Bar(Context context, Display on, float u, float share) {
            super(context);
            this.u = u;
            size = size(on);
            still = own.still;
            this.share = new Glide(share, still);
            DisplayCutout cutout = on.getCutout();
            // As on Cartigan's own pages, which stay away from the camera of a phone.
            top = cutout == null ? 0 : cutout.getSafeInsetTop();
            setContentDescription("Volume");
            setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
        }

        private boolean place() {
            int wide = (int) Math.ceil((WIDE + 2 * ROOM + 8) * u), high = (int) Math.ceil(top + (REST + HIGH + ROOM) * u);
            WindowManager.LayoutParams form = new WindowManager.LayoutParams(Math.min(wide, size.x), high, WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,
                    WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE | WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE
                            | WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN | WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS
                            | WindowManager.LayoutParams.FLAG_HARDWARE_ACCELERATED, PixelFormat.TRANSLUCENT);
            form.gravity = Gravity.TOP | Gravity.CENTER_HORIZONTAL;
            form.layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
            if (android.os.Build.VERSION.SDK_INT >= 30) form.setFitInsetsTypes(0);
            form.setTitle("Cartigan volume");
            try {
                getContext().getSystemService(WindowManager.class).addView(this, form);
                return true;
            } catch (RuntimeException refused) {
                return false;
            }
        }

        /** Goes now, because Android has something to say. */
        static void leave() {
            if (open == null) return;
            open.last = Math.min(open.last, Slider.now() - STAYS);
            open.run();
        }

        static void drop() {
            Bar own = open;
            if (own == null) return;
            open = null;
            own.removeCallbacks(own.wake);
            Choreographer.getInstance().removeFrameCallback(own);
            try {
                own.getContext().getSystemService(WindowManager.class).removeViewImmediate(own);
            } catch (RuntimeException already) {
                // It went with its screen.
            }
        }

        private void run() {
            if (runs || open != this) return;
            runs = true;
            Choreographer.getInstance().postFrameCallback(this);
        }

        /** At every picture that the screen shows, as long as something moves. */
        @Override public void doFrame(long nanos) {
            runs = false;
            if (open != this) return;
            frame = nanos / 1e9;
            double left = last + STAYS - frame;
            if (left < (still ? 0 : -GOES)) {
                drop();
                return;
            }
            invalidate();
            removeCallbacks(wake);
            if (frame - since < COMES || share.moves(frame) || left <= 0) run();
            else postDelayed(wake, Math.max(1, Math.round(1000 * left)));
        }

        @Override protected void onDraw(Canvas canvas) {
            if (pieces == null || pieces.plate.getWidth() != (int) Math.ceil((WIDE + 2 * ROOM) * u)) return;
            float come = still ? 1 : Glide.ease((float) ((frame - since) / COMES));
            float seen = come * (1 - (still ? 0 : Shapes.clamp((float) ((frame - last - STAYS) / GOES), 0, 1)));
            float left = (getWidth() - WIDE * u) / 2 + 4 * u * share.shake(frame), up = top + (REST - (1 - seen) * (REST + 54)) * u;
            float kick = share.kick(frame), full = Shapes.clamp(share.at(frame), 0, 1);
            Paint paint = own.paint;
            paint.setColor(Look.clear(Color.BLACK, seen));
            canvas.drawBitmap(pieces.shadow, left - ROOM * u, up - ROOM * u, paint);
            paint.setColor(Color.BLACK);
            canvas.drawBitmap(pieces.plate, left - ROOM * u, up - ROOM * u, paint);
            float middle = up + HIGH / 2 * u;
            pieces.slider.sign(canvas, full < 0.005f ? "quiet" : "loud", true, left + 25.5f * u, middle, 21 * u, kick);
            pieces.slider.draw(canvas, left + 50 * u, up + 16 * u, full, kick, true);
            own.number(canvas, Math.round(100 * full) + "%", left + (WIDE - 12) * u, middle, (13 + 1.4f * kick) * u, own.ink);
        }
    }
}

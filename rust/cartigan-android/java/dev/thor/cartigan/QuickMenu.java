package dev.thor.cartigan;

import android.accessibilityservice.AccessibilityService;
import android.animation.ValueAnimator;
import android.content.Context;
import android.content.Intent;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.PixelFormat;
import android.graphics.RectF;
import android.media.AudioManager;
import android.view.Display;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.WindowManager;
import android.view.animation.DecelerateInterpolator;
import java.util.List;

/**
 * What the AYN button opens on top of any app or game: volume, brightness, ten keys, on a Thor its
 * speed, fan and stick lights, the notifications, which open right in it, and what another app plays. It looks like the strip in ayn.rs but needs nothing of
 * Cartigan to run. While it is open the buttons belong to it, and the game keeps running below.
 */
final class QuickMenu extends View {
    /** Seconds without a touch until it leaves by itself. */
    private static final long STAYS = 15_000;
    private static final int KEYS = 2, KNOBS = 3, PLAYER = 4, SLOW = 330, FAST = 90;
    /** Two rows of keys. */
    private static final int ACROSS = 5;
    private static final String[] ICONS = {"home", "bell", "keyboard", "recents", "sleep", "wifi", "bluetooth", "quiet", "screenshot", "settings"};
    private static final String[] NAMES = {"Home", "Notifications", "Keyboard", "Recents", "Sleep", "Wi-Fi", "Bluetooth", "Mute", "Capture", "Settings"};
    /** How high the menu, one notification, and what is above and below the list are. */
    private static final float SHORT = 228, LINE = 50, HEAD = 46, FOOT = 34;
    /** How much higher it is with the Thor's own settings. */
    private static final float MORE = 52;
    /** And with what another app plays, and how high that row is. */
    private static final float TUNE = 50, SONG = 46;
    /** What the four places in it do, from the left. */
    private static final String[] ORDERS = {"open", "back", "toggle", "next"};
    private static final String[] TURNS = {"speed", "fan", "sticks"}, TITLES = {"Speed", "Fan", "Stick lights"},
            SPEEDS = {"Standard", "Performance", "High"};
    /** The Thor's numbers for its fan. The faster it runs, the fewer of the quiet ones there are. */
    private static final int[] FANS = {0, 1, 4, 5};
    private static final String[] WINDS = {"Off", "Quiet", "Smart", "Sport"};
    private static QuickMenu open;

    private final AccessibilityService service;
    private final HomeActivity below;
    private final AudioManager audio;
    private final Look look;
    private final Paint paint;
    /** This device has them, and Cartigan may turn them. */
    private final boolean turns;
    /** What they are now, or -1. */
    private final int[] knobs = {-1, -1, -1};
    private int knob, asked;
    /** 0 is the volume, 1 the brightness, 2 the keys, 3 the Thor's own settings, and 4 what another app plays. */
    private int row, key, held, dragged = -1;
    /** What another app plays, or null. The last one stays in sight while its row leaves. */
    private Players.Now guest, seen;
    private int order = 2;
    /** When its row left from under the choice. A press right after that was meant for it. */
    private long thrown = -1000;
    /** How far its row is there, from 0 to 1. */
    private float tuned;
    private ValueAnimator tuning;
    /** The notifications are open. They stay in memory only while that is so. */
    private boolean listed;
    /** Null while the player doesn't allow them. */
    private List<Notices.Line> lines = List.of();
    private int line;
    /** How far the list is scrolled, and the menu has grown to hold it from 0 to 1. */
    private float top, grown;
    private float fingerY, fromTop;
    private boolean scrolls;
    /** Where the finger came down. */
    private String touched;
    private ValueAnimator growing;
    private final java.util.Map<String, android.graphics.drawable.Drawable> icons = new java.util.HashMap<>();
    /** The keys that went down while a menu was open. Their end belongs here too, even after it left. */
    private static final java.util.Set<Integer> down = new java.util.HashSet<>();
    /** The stick has been at rest, so what it does now is meant for this. */
    private boolean calmX, calmY;
    private boolean moved, started;
    private float shown, light;
    /** What the two sliders show, on its way to what they are. */
    private final Glide[] slides;
    private boolean leaving;
    private final Runnable leave = this::close;
    private final Runnable watch = new Runnable() {
        @Override public void run() {
            // Whoever changes them, the bars follow.
            if (dragged < 0) light = share(Light.level(service));
            invalidate();
            postDelayed(this, 250);
        }
    };
    private final Runnable again = new Runnable() {
        @Override public void run() {
            if (held == 0) return;
            if (!push(held)) removeCallbacks(this);
            else postDelayed(this, FAST);
        }
    };

    /** Closes the one that is open. Returns false if there is none. */
    static boolean shut() {
        if (open == null || open.leaving) return false;
        open.close();
        return true;
    }

    /** `below` has an app of the player over it, or is null. */
    static boolean show(AccessibilityService service, HomeActivity below) {
        drop();
        List<Display> screens = Displays.own(service);
        // The upper screen, where the game is.
        return !screens.isEmpty() && show(service, below, screens.get(0), false);
    }

    private static boolean show(AccessibilityService service, HomeActivity below, Display on, boolean moved) {
        QuickMenu menu = new QuickMenu(service.createDisplayContext(on), service, below);
        WindowManager.LayoutParams form = new WindowManager.LayoutParams(-1, -1, WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,
                WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN | WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS
                        | WindowManager.LayoutParams.FLAG_HARDWARE_ACCELERATED, PixelFormat.TRANSLUCENT);
        form.layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
        form.setTitle("Cartigan quick menu");
        try {
            menu.getContext().getSystemService(WindowManager.class).addView(menu, form);
        } catch (RuntimeException refused) {
            return false;
        }
        open = menu;
        menu.moved = moved;
        // The stick only reaches the screen that Android listens to.
        menu.postDelayed(menu::settle, 350);
        return true;
    }

    /** Goes to the other screen if this one gets no buttons there. */
    private void settle() {
        if (open != this || started) return;
        List<Display> screens = Displays.own(service);
        if (!hasWindowFocus() && !moved && screens.size() > 1) {
            gone();
            if (show(service, below, screens.get(1), true)) return;
            show(service, below, screens.get(0), true);
            return;
        }
        start();
    }

    private void start() {
        if (started) return;
        started = true;
        glide(1, 280);
    }

    @Override public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        if (focused) start();
        else {
            hold(0);
            lastX = lastY = 0;
            calmX = calmY = false;
        }
    }

    /** A button on either screen, before any app hears of it. Returns true if it belongs here. */
    static boolean press(KeyEvent event) {
        if (open != null) return open.take(event);
        // One that begins now is the game's from start to end.
        boolean ours = down.remove(event.getKeyCode());
        return ours && event.getAction() == KeyEvent.ACTION_UP;
    }

    /** Another app posted or removed a notification. */
    static void noticed() {
        if (open != null) open.read();
    }

    /** What another app plays changed. */
    static void played() {
        if (open != null) open.hear();
    }

    static void drop() {
        if (open != null) open.gone();
    }

    static boolean isOpen() { return open != null && !open.leaving; }

    /** A volume button changed something, or wanted to go past the end. Returns false if no menu shows it. */
    static boolean stepped(boolean past) {
        if (!isOpen()) return false;
        open.stay();
        open.slides[0].press(past, Slider.now());
        open.invalidate();
        return true;
    }

    private QuickMenu(Context context, AccessibilityService service, HomeActivity below) {
        super(context);
        this.service = service;
        this.below = below;
        audio = service.getSystemService(AudioManager.class);
        light = share(Light.level(service));
        look = new Look(service);
        turns = Below.knobs(service) == 2;
        paint = look.paint;
        slides = new Glide[] {new Glide(Rocker.share(audio), look.still), new Glide(light, look.still)};
        setFocusable(true);
        setFocusableInTouchMode(true);
        setContentDescription("Quick menu");
        stay();
        post(watch);
        read();
        learn();
        hear();
        tuned = guest == null ? 0 : 1;
        if (tuning != null) tuning.cancel();
    }

    @Override protected void onAttachedToWindow() {
        super.onAttachedToWindow();
        requestFocus();
    }

    private void glide(float to, int time) {
        ValueAnimator way = ValueAnimator.ofFloat(shown, to);
        way.setDuration(time);
        way.setInterpolator(new DecelerateInterpolator(1.8f));
        way.addUpdateListener(at -> {
            shown = (float) at.getAnimatedValue();
            invalidate();
            if (leaving && at.getAnimatedFraction() >= 1) gone();
        });
        way.start();
    }

    private void stay() {
        removeCallbacks(leave);
        // A list takes longer to read.
        postDelayed(leave, listed ? 4 * STAYS : STAYS);
    }

    private void close() {
        if (leaving) return;
        leaving = true;
        held = 0;
        glide(0, 170);
        // Even if nothing draws any more.
        postDelayed(this::gone, 600);
    }

    private void gone() {
        if (open != this) return;
        open = null;
        removeCallbacks(watch);
        removeCallbacks(leave);
        removeCallbacks(again);
        try {
            getContext().getSystemService(WindowManager.class).removeViewImmediate(this);
        } catch (RuntimeException already) {
            // It went with its screen.
        }
    }

    // Values ------------------------------------------------------------------------------------

    /** The same curve as in power.rs, so a step looks as large in the dark. */
    private static float share(int level) {
        return (float) Math.pow((Math.max(1, level) - 1) / 254.0, 1 / 2.2);
    }

    private void setLight(float to) {
        float wanted = Math.max(0.03f, Math.min(1, to));
        if (Light.set(service, (int) Math.round(1 + 254 * Math.pow(wanted, 2.2)))) {
            light = wanted;
            invalidate();
            return;
        }
        // Android asks the player for this first.
        gone();
        start(new Intent(android.provider.Settings.ACTION_MANAGE_WRITE_SETTINGS, android.net.Uri.parse("package:" + service.getPackageName())));
    }

    private float loud() { return Rocker.share(audio); }

    private void setLoud(int level) {
        int most = audio.getStreamMaxVolume(AudioManager.STREAM_MUSIC);
        Rocker.forget();
        try {
            audio.setStreamVolume(AudioManager.STREAM_MUSIC, Math.max(0, Math.min(most, level)), 0);
        } catch (SecurityException quiet) {
            // Do Not Disturb keeps it.
        }
        invalidate();
    }

    /** The same, and the slider shows it. */
    private boolean push(int way) {
        boolean went = step(way);
        if (row < KEYS) {
            slides[row].press(!went, Slider.now());
            invalidate();
        }
        return went;
    }

    /** Returns false at the end, where holding on does nothing more. */
    private boolean step(int way) {
        if (row == 0) {
            int before = audio.getStreamVolume(AudioManager.STREAM_MUSIC);
            setLoud(before + way);
            if (audio.getStreamVolume(AudioManager.STREAM_MUSIC) == before) return false;
        } else if (row == 1 && !android.provider.Settings.System.canWrite(service)) {
            setLight(light);
            return false;
        } else if (row == 1) {
            int level = Light.level(service);
            if (way < 0 ? level <= 1 : level >= 255) return false;
            float to = Math.round(light * 20 + way) / 20f;
            // The first levels are far apart for the eye, so a step is never less than one of them.
            setLight(way < 0 ? Math.min(to, share(level - 1)) : Math.max(to, share(level + 1)));
        } else if (row == KNOBS) {
            if (knob + way < 0 || knob + way >= TURNS.length) return false;
            knob += way;
            invalidate();
        } else if (row == PLAYER) {
            int next = order + way;
            while (next > 0 && next < ORDERS.length && !can(next)) next += way;
            if (next < 0 || next >= ORDERS.length) return false;
            order = next;
            invalidate();
        } else {
            int next = key + way;
            // Each row ends at its own end.
            if (next < 0 || next / ACROSS != key / ACROSS) return false;
            key = next;
            invalidate();
        }
        stay();
        return true;
    }

    private void mute() {
        Rocker.mute(audio);
        invalidate();
    }

    /** An app stands over Cartigan's lower half, so the first key brings that back. */
    private boolean covers() {
        return below != null && below.isBeside();
    }

    private void use(int which) {
        stay();
        key = which;
        if (ICONS[which].equals("quiet")) {
            mute();
            return;
        }
        if (ICONS[which].equals("bell")) {
            list(true);
            return;
        }
        // It is not part of a picture, and gives the buttons back before anything opens.
        gone();
        switch (ICONS[which]) {
            case "home" -> {
                if (covers()) below.cover();
                else home();
            }
            case "wifi" -> start(new Intent(android.provider.Settings.Panel.ACTION_WIFI));
            case "bluetooth" -> start(new Intent(android.provider.Settings.ACTION_BLUETOOTH_SETTINGS));
            case "settings" -> start(new Intent(android.provider.Settings.ACTION_SETTINGS));
            case "keyboard" -> Keyboard.summon(service);
            default -> AynKeys.perform(ICONS[which]);
        }
    }

    private void home() {
        start(new Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_HOME).setClass(service, HomeActivity.class));
    }

    private void start(Intent intent) {
        try {
            service.startActivity(intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
        } catch (RuntimeException missing) {
            // Nothing opens, and the game goes on.
        }
    }

    // The Thor's own settings -------------------------------------------------------------------

    /** The helper answers from another process, so this waits elsewhere. */
    private void learn() {
        if (!turns) return;
        int which = ++asked;
        Below.look(service, thor -> post(() -> {
            // A press since then knows better.
            if (which != asked) return;
            for (int at = 0; at < TURNS.length; at++) knobs[at] = at == 2 ? (thor.has("sticks") ? thor.optBoolean("sticks") ? 1 : 0 : -1) : thor.optInt(TURNS[at], -1);
            invalidate();
        }));
    }

    private String says(int at) {
        int now = knobs[at];
        if (now < 0) return "\u2026";
        if (at == 0) return SPEEDS[Math.min(2, now)];
        if (at == 2) return now > 0 ? "On" : "Off";
        int wind = java.util.Arrays.binarySearch(FANS, now);
        return wind < 0 ? "Your own" : WINDS[wind];
    }

    /** Goes to the next choice, and from the last one to the first. */
    private void turn(int at) {
        stay();
        int now = knobs[at];
        if (now < 0) return;
        int next = (now + 1) % (at == 0 ? 3 : 2);
        if (at == 1) {
            int wind = java.util.Arrays.binarySearch(FANS, now), least = Math.max(0, knobs[0]);
            next = wind < 0 ? 4 : wind + 1 < FANS.length ? FANS[wind + 1] : FANS[Math.min(2, least)];
        }
        knobs[at] = next;
        asked++;
        invalidate();
        // The fan can change with the speed, and the Thor may not take it, so it is asked again.
        Below.turn(service, TURNS[at], next, took -> post(this::learn));
    }

    // What another app plays --------------------------------------------------------------------

    private void hear() {
        guest = locked() ? null : Players.now();
        if (guest != null) seen = guest;
        else if (row == PLAYER) {
            row = turns ? KNOBS : KEYS;
            thrown = android.os.SystemClock.uptimeMillis();
        }
        if (guest != null && !can(order)) order = 2;
        invalidate();
        float to = guest == null ? 0 : 1;
        if (tuning != null) tuning.cancel();
        if (tuned == to) return;
        tuning = ValueAnimator.ofFloat(tuned, to);
        tuning.setDuration(230);
        tuning.setInterpolator(new DecelerateInterpolator(1.8f));
        tuning.addUpdateListener(at -> {
            tuned = (float) at.getAnimatedValue();
            invalidate();
        });
        tuning.start();
    }

    /** Whether the app listens to that. */
    private boolean can(int at) {
        return guest != null && (at != 1 || guest.back()) && (at != 3 || guest.next());
    }

    private void order(int at) {
        stay();
        if (!can(at)) return;
        if (at == 0) {
            List<Display> screens = Displays.own(service);
            if (screens.isEmpty()) return;
            gone();
            Players.use(service, ORDERS[at], screens.get(0).getDisplayId());
            return;
        }
        Players.use(service, ORDERS[at], 0);
    }

    private RectF song() {
        RectF sheet = sheet(0);
        float u = unit(), over = sheet.top + (turns ? SHORT + MORE : SHORT) * u - 2 * u;
        return new RectF(sheet.left + 10 * u, over, sheet.right - 10 * u, over + SONG * u);
    }

    /** The track itself, and its three buttons. */
    private RectF orderKey(int at) {
        RectF song = song();
        float u = unit(), half = 17 * u, x = song.right - (24 + 40 * (3 - at)) * u;
        if (at == 0) return new RectF(song.left, song.top, song.right - 126 * u, song.bottom);
        return new RectF(x - half, song.centerY() - half, x + half, song.centerY() + half);
    }

    private int orderAt(float x, float y) {
        for (int at = 0; guest != null && at < ORDERS.length; at++) if (orderKey(at).contains(x, y)) return at;
        return -1;
    }

    private void player(Canvas canvas) {
        float u = unit(), y = song().centerY();
        RectF song = song(), track = orderKey(0);
        look.tile(canvas, song, 16 * u, look.row, u);
        if (row == PLAYER && order == 0) {
            RectF own = new RectF(track);
            own.inset(3 * u, 3 * u);
            look.lit(canvas, own, 13 * u, u);
        }
        RectF art = new RectF(song.left + 6 * u, song.top + 6 * u, song.left + 40 * u, song.bottom - 6 * u);
        cover(canvas, art, 8 * u);
        float left = art.right + 9 * u, most = track.right - 4 * u - left;
        String title = seen.title().isEmpty() ? seen.app() : seen.title();
        String maker = seen.title().isEmpty() ? "Plays now" : seen.maker().isEmpty() ? seen.app() : seen.maker();
        look.text(canvas, look.fit(title, 13.6f * u, most), left, song.top + 12.5f * u, 13.6f * u, most + u, look.ink, Paint.Align.LEFT);
        look.text(canvas, look.fit(maker, 11.2f * u, most), left, song.top + 26.5f * u, 11.2f * u, most + u, look.muted, Paint.Align.LEFT);
        if (seen.length() > 0) {
            RectF bar = new RectF(left, song.top + 36 * u, left + most, song.top + 39.6f * u);
            look.fill(canvas, bar, 1.8f * u, look.groove);
            float share = Math.min(1, seen.at() / (float) seen.length());
            look.fill(canvas, new RectF(left, bar.top, left + Math.max(bar.height(), most * share), bar.bottom), 1.8f * u, look.accent);
        }
        for (int at = 1; at < ORDERS.length; at++) {
            RectF key = orderKey(at);
            boolean on = row == PLAYER && order == at;
            if (on) look.lit(canvas, key, 17 * u, u);
            else if (at == 2) look.tile(canvas, key, 17 * u, look.panel, u);
            sign(canvas, at, key.centerX(), y, u, guest == null || can(at) ? look.ink : Look.clear(look.ink, 0.3f));
        }
    }

    private final android.graphics.Path shape = new android.graphics.Path();
    private final android.graphics.Matrix fit = new android.graphics.Matrix();
    private Bitmap shaded;
    private android.graphics.BitmapShader shade;

    /** A square of the cover with round corners, or the icon of a note. */
    private void cover(Canvas canvas, RectF at, float round) {
        Bitmap picture = Players.picture();
        if (picture == null) {
            look.fill(canvas, at, round, look.groove);
            shape.rewind();
            float x = at.centerX(), y = at.centerY(), s = at.width() / 34;
            shape.addOval(x - 7 * s, y + 3 * s, x + s, y + 9 * s, android.graphics.Path.Direction.CW);
            shape.addRect(x - 1.2f * s, y - 9 * s, x + s, y + 6 * s, android.graphics.Path.Direction.CW);
            shape.addRoundRect(x - 1.2f * s, y - 9 * s, x + 7 * s, y - 5 * s, s, s, android.graphics.Path.Direction.CW);
            paint.setColor(look.ink);
            canvas.drawPath(shape, paint);
            return;
        }
        if (picture != shaded) {
            shaded = picture;
            shade = new android.graphics.BitmapShader(picture, android.graphics.Shader.TileMode.CLAMP, android.graphics.Shader.TileMode.CLAMP);
        }
        float scale = Math.max(at.width() / picture.getWidth(), at.height() / picture.getHeight());
        fit.setScale(scale, scale);
        fit.postTranslate(at.centerX() - picture.getWidth() * scale / 2, at.centerY() - picture.getHeight() * scale / 2);
        shade.setLocalMatrix(fit);
        paint.setShader(shade);
        look.fill(canvas, at, round, Color.WHITE);
        paint.setShader(null);
    }

    /** Back, pause or play, and next. */
    private void sign(Canvas canvas, int which, float x, float y, float u, int ink) {
        shape.rewind();
        if (which == 2 && seen.plays()) {
            for (int side = -1; side <= 1; side += 2) {
                float at = x + side * 4.3f * u;
                shape.addRoundRect(at - 2.2f * u, y - 7.3f * u, at + 2.2f * u, y + 7.3f * u, 1.6f * u, 1.6f * u, android.graphics.Path.Direction.CW);
            }
        } else {
            float way = which == 1 ? -1 : 1, wide = which == 2 ? 6 : 5, from = x - way * (which == 2 ? 4.5f : 6) * u;
            shape.moveTo(from, y - 6.4f * u);
            shape.lineTo(from + way * 2 * wide * u, y);
            shape.lineTo(from, y + 6.4f * u);
            shape.close();
            if (which != 2) shape.addRoundRect(x + 4.6f * way * u - 1.3f * u, y - 6.6f * u, x + 4.6f * way * u + 1.3f * u, y + 6.6f * u, u, u, android.graphics.Path.Direction.CW);
        }
        paint.setColor(ink);
        canvas.drawPath(shape, paint);
    }

    // Notifications -----------------------------------------------------------------------------

    private void read() {
        String chosen = lines == null || line >= lines.size() ? null : lines.get(line).key();
        // Nobody reads them on a locked device.
        lines = locked() ? List.of() : Notices.lines(service);
        int count = lines == null ? 0 : lines.size(), same = find(chosen);
        line = same >= 0 ? same : Math.max(0, Math.min(count - 1, line));
        keep(false);
        invalidate();
    }

    private boolean locked() {
        return service.getSystemService(android.app.KeyguardManager.class).isKeyguardLocked();
    }

    /** New ones come in at the top while the player looks at another one. */
    private int find(String which) {
        for (int at = 0; which != null && lines != null && at < lines.size(); at++) if (lines.get(at).key().equals(which)) return at;
        return -1;
    }

    /** Opens or closes the list inside the menu. What runs below notices nothing of it. */
    private void list(boolean on) {
        if (listed == on) return;
        listed = on;
        stay();
        hold(0);
        dragged = -1;
        if (on) {
            line = 0;
            top = 0;
            read();
        }
        if (growing != null) growing.cancel();
        growing = ValueAnimator.ofFloat(grown, on ? 1 : 0);
        growing.setDuration(230);
        growing.setInterpolator(new DecelerateInterpolator(1.8f));
        growing.addUpdateListener(at -> {
            grown = (float) at.getAnimatedValue();
            invalidate();
        });
        growing.start();
    }

    /** The part of the menu that the list has, once it is open. */
    private RectF room() {
        RectF sheet = sheet(1);
        float u = unit();
        return new RectF(sheet.left, sheet.top + HEAD * u, sheet.right, sheet.bottom - FOOT * u);
    }

    private float bottom() {
        return lines == null ? 0 : Math.max(0, lines.size() * LINE * unit() - room().height());
    }

    /** Scrolls no further than the list goes, and with `chosen` to where that one can be seen. */
    private void keep(boolean chosen) {
        float u = unit();
        if (chosen) top = Math.max((line + 1) * LINE * u - room().height(), Math.min(line * LINE * u, top));
        top = Math.max(0, Math.min(bottom(), top));
    }

    private void openLine() {
        if (lines == null) {
            gone();
            start(new Intent(android.provider.Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS));
            return;
        }
        List<Display> screens = Displays.own(service);
        if (line >= lines.size() || screens.isEmpty()) return;
        String which = lines.get(line).key();
        // Only now something else comes in front, because the player asked for it.
        gone();
        Notices.use(service, which, true, screens.get(0).getDisplayId());
    }

    private void remove(boolean all) {
        if (lines == null || line >= lines.size()) return;
        Notices.use(service, all ? "" : lines.get(line).key(), false, 0);
        stay();
    }

    private int lineAt(float x, float y) {
        RectF room = room();
        if (lines == null || !room.contains(x, y)) return -1;
        int at = (int) ((y - room.top + top) / (LINE * unit()));
        return at < lines.size() ? at : -1;
    }

    private void tapLine(float x, float y) {
        RectF sheet = sheet(1);
        float u = unit();
        if (y < sheet.top + HEAD * u) {
            if (x > sheet.right - 112 * u && lines != null) remove(true);
            else if (x < sheet.left + 60 * u) list(false);
            return;
        }
        if (lines == null) {
            openLine();
            return;
        }
        int at = find(touched);
        if (at < 0) return;
        line = at;
        if (x > sheet.right - 46 * u) remove(false);
        else openLine();
    }

    // Input -------------------------------------------------------------------------------------

    private void hold(int way) {
        if (held == way || listed && way != 0) return;
        held = way;
        removeCallbacks(again);
        if (way == 0 || leaving) return;
        stay();
        if (push(way)) postDelayed(again, SLOW);
    }

    private void move(int way) {
        stay();
        if (listed) {
            line = Math.max(0, Math.min(lines == null ? 0 : lines.size() - 1, line + way));
            keep(true);
            invalidate();
            return;
        }
        int next = key + way * ACROSS;
        if (row == KEYS && next >= 0 && next < ICONS.length) key = next;
        else {
            if (row < KEYS && row + way == KEYS) key %= ACROSS;
            // Down from the keys to what is below them, and back up to the last row of keys.
            if (row == KEYS && way > 0 && turns) knob = key % ACROSS * TURNS.length / ACROSS;
            if (row == KNOBS && way < 0) key = ICONS.length - ACROSS + knob * (ACROSS - 1) / (TURNS.length - 1);
            int to = row + way;
            if (to == KNOBS && !turns) to += way;
            if (to == PLAYER && guest == null) to = row;
            row = Math.max(0, Math.min(PLAYER, to));
        }
        invalidate();
    }

    private boolean take(KeyEvent event) {
        int code = event.getKeyCode();
        boolean known = KeyEvent.isGamepadButton(code) || switch (code) {
            case KeyEvent.KEYCODE_DPAD_LEFT, KeyEvent.KEYCODE_DPAD_RIGHT, KeyEvent.KEYCODE_DPAD_UP, KeyEvent.KEYCODE_DPAD_DOWN,
                    KeyEvent.KEYCODE_ENTER, KeyEvent.KEYCODE_DPAD_CENTER, KeyEvent.KEYCODE_BACK, KeyEvent.KEYCODE_ESCAPE -> true;
            default -> false;
        };
        // Home and power work as always. The volume buttons have their own way here, see Rocker.java.
        if (!known) return false;
        if (event.getAction() != KeyEvent.ACTION_DOWN) {
            // Whoever saw it go down also sees it come up.
            if (!down.remove(code)) return false;
            if (code == KeyEvent.KEYCODE_DPAD_LEFT || code == KeyEvent.KEYCODE_DPAD_RIGHT) hold(0);
            // On the way up, so the game doesn't get half of the press.
            if (code == KeyEvent.KEYCODE_BUTTON_B || code == KeyEvent.KEYCODE_BACK || code == KeyEvent.KEYCODE_ESCAPE) {
                if (listed) list(false);
                else close();
            }
            return true;
        }
        if (event.getRepeatCount() > 0) {
            boolean ours = down.contains(code);
            if (ours && listed && !leaving && code == KeyEvent.KEYCODE_DPAD_UP) move(-1);
            if (ours && listed && !leaving && code == KeyEvent.KEYCODE_DPAD_DOWN) move(1);
            return ours;
        }
        down.add(code);
        if (leaving) return true;
        switch (code) {
            case KeyEvent.KEYCODE_DPAD_LEFT -> hold(-1);
            case KeyEvent.KEYCODE_DPAD_RIGHT -> hold(1);
            case KeyEvent.KEYCODE_DPAD_UP -> move(-1);
            case KeyEvent.KEYCODE_DPAD_DOWN -> move(1);
            case KeyEvent.KEYCODE_BUTTON_A, KeyEvent.KEYCODE_ENTER, KeyEvent.KEYCODE_DPAD_CENTER -> press();
            case KeyEvent.KEYCODE_BUTTON_X -> { if (listed) remove(false); }
            case KeyEvent.KEYCODE_BUTTON_Y -> { if (listed) remove(true); }
            default -> { }
        }
        return true;
    }

    private void press() {
        stay();
        if (android.os.SystemClock.uptimeMillis() - thrown < 700) return;
        if (listed) openLine();
        else if (row == 0) mute();
        else if (row == 1) setLight(light > 0.15f ? 0.1f : 0.7f);
        else if (row == KNOBS) turn(knob);
        else if (row == PLAYER) order(order);
        else use(key);
    }

    private float lastX, lastY;

    /** The D-pad and the left stick of a controller that reports them as axes. */
    @Override public boolean dispatchGenericMotionEvent(MotionEvent event) {
        if (!event.isFromSource(InputDevice.SOURCE_CLASS_JOYSTICK)) return super.dispatchGenericMotionEvent(event);
        float x = axis(event, MotionEvent.AXIS_HAT_X, MotionEvent.AXIS_X), y = axis(event, MotionEvent.AXIS_HAT_Y, MotionEvent.AXIS_Y);
        if (x != lastX && calmX) hold((int) x);
        if (y != lastY && y != 0 && calmY && !leaving) move((int) y);
        calmX |= x == 0;
        calmY |= y == 0;
        lastX = x;
        lastY = y;
        return true;
    }

    private static float axis(MotionEvent event, int hat, int stick) {
        float value = event.getAxisValue(hat);
        if (Math.abs(value) < 0.5f) value = event.getAxisValue(stick);
        return Math.abs(value) < 0.6f ? 0 : Math.signum(value);
    }

    @Override public boolean onTouchEvent(MotionEvent event) {
        if (leaving) return true;
        stay();
        float x = event.getX(), y = event.getY();
        switch (event.getActionMasked()) {
            case MotionEvent.ACTION_DOWN -> {
                if (!sheet().contains(x, y)) {
                    close();
                    return true;
                }
                scrolls = false;
                fingerY = y;
                fromTop = top;
                if (listed) {
                    int at = lineAt(x, y);
                    touched = at < 0 ? null : lines.get(at).key();
                    if (at >= 0) line = at;
                    invalidate();
                    return true;
                }
                for (int at = 0; at < KEYS; at++) {
                    RectF line = track(at);
                    if (Math.abs(y - line.centerY()) > 17 * unit()) continue;
                    row = at;
                    if (at == 1 && !android.provider.Settings.System.canWrite(service)) {
                        setLight(light);
                        return true;
                    }
                    float reach = 9 * unit();
                    if (x < line.left - reach && x > line.left - 42 * unit()) hold(-1);
                    else if (x > line.right + reach && x < line.right + 42 * unit()) hold(1);
                    else if (x >= line.left - reach && x <= line.right + reach) {
                        dragged = at;
                        slide(x);
                    }
                }
                int which = keyAt(x, y);
                if (which >= 0) {
                    row = KEYS;
                    key = which;
                }
                int turned = knobAt(x, y);
                if (turned >= 0) {
                    row = KNOBS;
                    knob = turned;
                }
                int ordered = orderAt(x, y);
                if (ordered >= 0) {
                    row = PLAYER;
                    order = ordered;
                }
                invalidate();
            }
            case MotionEvent.ACTION_MOVE -> {
                if (dragged >= 0) slide(x);
                if (!listed) return true;
                scrolls |= Math.abs(y - fingerY) > 9 * unit();
                if (scrolls) top = Math.max(0, Math.min(bottom(), fromTop + fingerY - y));
                invalidate();
            }
            case MotionEvent.ACTION_UP -> {
                if (listed) {
                    if (!scrolls) tapLine(x, y);
                    return true;
                }
                boolean free = dragged < 0 && held == 0;
                dragged = -1;
                hold(0);
                if (free && row == KEYS && keyAt(x, y) == key) use(key);
                if (free && row == KNOBS && knobAt(x, y) == knob) turn(knob);
                if (free && row == PLAYER && orderAt(x, y) == order) order(order);
            }
            default -> {
                dragged = -1;
                hold(0);
            }
        }
        return true;
    }

    private void slide(float x) {
        RectF line = track(dragged);
        float share = Math.max(0, Math.min(1, (x - line.left) / line.width()));
        if (dragged == 0) setLoud(Math.round(share * audio.getStreamMaxVolume(AudioManager.STREAM_MUSIC)));
        else setLight(share);
    }

    private int keyAt(float x, float y) {
        for (int at = 0; at < ICONS.length; at++) if (place(at).contains(x, y)) return at;
        return -1;
    }

    // Picture, in the measures of ayn.rs --------------------------------------------------------

    private float unit() {
        // A lower screen is narrower, so there it takes the whole width, as long as all of it fits.
        boolean narrow = getWidth() < 1.4f * getHeight();
        return narrow ? Math.min(getWidth() / 418f, getHeight() / 364f) : 1.14f * Math.min(getWidth() / 701f, getHeight() / 394f);
    }

    private RectF sheet() {
        return sheet(grown);
    }

    private RectF sheet(float grown) {
        float u = unit(), wide = Math.min(388 * u, getWidth() - 16 * u), left = (getWidth() - wide) / 2, over = 10 * u;
        float small = ((turns ? SHORT + MORE : SHORT) + TUNE * tuned) * u, tall = Math.max(small, Math.min(330 * u, getHeight() - 20 * u));
        return new RectF(left, over, left + wide, over + small + (tall - small) * grown);
    }

    private RectF track(int at) {
        RectF sheet = sheet();
        float u = unit(), top = sheet.top + (22 + 35 * at) * u;
        return new RectF(sheet.left + 84 * u, top, sheet.right - 100 * u, top + 11 * u);
    }

    private RectF place(int at) {
        RectF sheet = sheet();
        float u = unit(), slot = (sheet.width() - 20 * u) / ACROSS, left = sheet.left + 10 * u + at % ACROSS * slot;
        float over = sheet.top + (85 + 69 * (at / ACROSS)) * u;
        return new RectF(left, over, left + slot, over + 68 * u);
    }

    private RectF pill(int at) {
        RectF sheet = sheet();
        float u = unit(), slot = (sheet.width() - 20 * u) / TURNS.length, left = sheet.left + 10 * u + at * slot, over = sheet.top + 226 * u;
        return new RectF(left + 3 * u, over, left + slot - 3 * u, over + 42 * u);
    }

    private int knobAt(float x, float y) {
        for (int at = 0; turns && at < TURNS.length; at++) if (pill(at).contains(x, y)) return at;
        return -1;
    }

    @Override protected void onDraw(Canvas canvas) {
        float u = unit();
        canvas.drawColor(Color.argb((int) (87 * shown), 10, 22, 38));
        RectF sheet = sheet();
        canvas.save();
        canvas.translate(0, (shown - 1) * (sheet.height() + 26 * u));
        paint.setShadowLayer(14 * u, 0, 5 * u, 0x57000000);
        look.base(canvas, sheet, 24 * u, look.panel, u);
        paint.clearShadowLayer();
        look.tile(canvas, sheet, 24 * u, look.panel, u);
        if (grown > 0.02f) {
            canvas.saveLayerAlpha(sheet, (int) (255 * grown));
            notices(canvas);
            canvas.restore();
        }
        if (grown < 0.98f) {
            canvas.saveLayerAlpha(sheet, (int) (255 * (1 - grown)));
            keys(canvas);
            canvas.restore();
        }
        canvas.restore();
    }

    private void notices(Canvas canvas) {
        float u = unit();
        RectF sheet = sheet(1), room = room();
        boolean some = lines != null && !lines.isEmpty();
        look.icon(canvas, "prev", sheet.left + 26 * u, sheet.top + 24 * u, 20 * u, look.muted);
        look.text(canvas, "Notifications", sheet.left + 46 * u, sheet.top + 24 * u, 17 * u, 200 * u, look.ink, Paint.Align.LEFT);
        if (some) {
            RectF clear = new RectF(sheet.right - 106 * u, sheet.top + 9 * u, sheet.right - 12 * u, sheet.top + 39 * u);
            look.tile(canvas, clear, 15 * u, look.row, u);
            letter(canvas, "Y", clear.left + 16 * u, clear.centerY());
            look.text(canvas, "Clear all", clear.left + 30 * u, clear.centerY(), 13 * u, 60 * u, look.ink, Paint.Align.LEFT);
        }
        if (!some) {
            String[] says = lines == null
                    ? new String[] {"Cartigan may not see them yet", "Press A and turn on Cartigan in Android's list."}
                    : new String[] {locked() ? "Unlock the screen to see them" : "Nothing new", "What your apps send you comes here."};
            look.icon(canvas, "bell", room.centerX(), room.centerY() - 40 * u, 34 * u, look.muted);
            look.text(canvas, says[0], room.centerX(), room.centerY(), 16 * u, room.width() - 40 * u, look.ink, Paint.Align.CENTER);
            look.text(canvas, says[1], room.centerX(), room.centerY() + 22 * u, 12.5f * u, room.width() - 40 * u, look.muted, Paint.Align.CENTER);
        }
        canvas.save();
        canvas.clipRect(room);
        for (int at = 0; some && at < lines.size(); at++) {
            float over = room.top + at * LINE * u - top;
            if (over > room.bottom || over + LINE * u < room.top) continue;
            Notices.Line each = lines.get(at);
            boolean chosen = at == line;
            RectF card = new RectF(sheet.left + 10 * u, over + 3 * u, sheet.right - 10 * u, over + (LINE - 3) * u);
            if (chosen) look.lit(canvas, card, 15 * u, u);
            else look.tile(canvas, card, 15 * u, look.row, u);
            int ink = look.ink, soft = chosen ? look.ink : look.muted;
            float y = card.centerY(), left = card.left + 48 * u, most = card.right - 44 * u;
            picture(canvas, each.app(), new RectF(card.left + 10 * u, y - 15 * u, card.left + 40 * u, y + 15 * u));
            String title = each.title().isEmpty() ? each.label() : each.title();
            look.text(canvas, look.fit(title, 14 * u, most - left - 58 * u), left, y - 9 * u, 14 * u, most - left, ink, Paint.Align.LEFT);
            look.text(canvas, each.when(), most, y - 9 * u, 11 * u, 54 * u, soft, Paint.Align.RIGHT);
            look.text(canvas, look.fit(each.text().isEmpty() ? each.label() : each.text(), 12 * u, most - left), left, y + 10 * u, 12 * u, most - left + u, soft, Paint.Align.LEFT);
            if (chosen) letter(canvas, "X", card.right - 21 * u, y);
            else look.icon(canvas, "close", card.right - 21 * u, y, 15 * u, soft);
        }
        canvas.restore();
        String keys = some ? "A  Open     X  Clear     B  Back" : lines == null ? "A  Allow     B  Back" : "B  Back";
        look.text(canvas, keys, sheet.centerX(), sheet.bottom - FOOT / 2 * u, 12 * u, sheet.width() - 30 * u, look.muted, Paint.Align.CENTER);
    }

    /** Which button of the controller does the same. */
    private void letter(Canvas canvas, String button, float x, float y) {
        float u = unit(), half = 9 * u;
        look.fill(canvas, new RectF(x - half, y - half, x + half, y + half), half, look.ink);
        look.text(canvas, button, x, y, 11.5f * u, 2 * half, look.panel, Paint.Align.CENTER);
    }

    private void picture(Canvas canvas, String app, RectF at) {
        android.graphics.drawable.Drawable icon = icons.computeIfAbsent(app, name -> {
            try {
                return service.getPackageManager().getApplicationIcon(name);
            } catch (android.content.pm.PackageManager.NameNotFoundException hidden) {
                return service.getPackageManager().getDefaultActivityIcon();
            }
        });
        icon.setBounds((int) at.left, (int) at.top, (int) at.right, (int) at.bottom);
        icon.draw(canvas);
    }

    private void keys(Canvas canvas) {
        float u = unit();
        float loud = loud();
        boolean quiet = loud == 0;
        slider(canvas, 0, quiet ? "quiet" : "loud", loud);
        slider(canvas, 1, "sun", light);
        if (turns) knobs(canvas);
        if (tuned > 0.5f && seen != null) {
            canvas.saveLayerAlpha(song(), (int) (255 * (2 * tuned - 1)));
            player(canvas);
            canvas.restore();
        }
        for (int at = 0; at < ICONS.length; at++) {
            RectF slot = place(at);
            boolean chosen = row == KEYS && key == at, back = at == 0 && covers(), mute = ICONS[at].equals("quiet");
            float x = slot.centerX(), y = slot.top + 24 * u;
            RectF disc = new RectF(x - 22 * u, y - 22 * u, x + 22 * u, y + 22 * u);
            if (chosen) look.lit(canvas, disc, 22 * u, u);
            else look.tile(canvas, disc, 22 * u, look.disc, u);
            String picture = back ? "close" : mute && quiet ? "loud" : ICONS[at];
            look.icon(canvas, picture, x, y, 24 * u, look.ink);
            String name = back ? "Close app" : mute && quiet ? "Sound on" : NAMES[at];
            look.text(canvas, name, x, y + 33 * u, 11.2f * u, slot.width() - 2 * u, chosen ? look.ink : look.muted, Paint.Align.CENTER);
            int count = lines == null || !ICONS[at].equals("bell") ? 0 : lines.size();
            if (count == 0) continue;
            float half = 8 * u;
            look.fill(canvas, new RectF(x + 8 * u, y - 19 * u, x + 8 * u + 2 * half, y - 19 * u + 2 * half), half, 0xffe5484d);
            look.text(canvas, count > 9 ? "9+" : String.valueOf(count), x + 16 * u, y - 11 * u, 10 * u, 2 * half, Color.WHITE, Paint.Align.CENTER);
        }
    }

    /** Three wide keys that say what is chosen. */
    private void knobs(Canvas canvas) {
        float u = unit();
        for (int at = 0; at < TURNS.length; at++) {
            RectF key = pill(at);
            boolean chosen = row == KNOBS && knob == at;
            if (chosen) look.lit(canvas, key, 15 * u, u);
            else look.tile(canvas, key, 15 * u, look.row, u);
            float room = key.width() - 16 * u;
            look.text(canvas, TITLES[at], key.centerX(), key.top + 13 * u, 10.5f * u, room, chosen ? look.ink : look.muted, Paint.Align.CENTER);
            look.text(canvas, says(at), key.centerX(), key.top + 28.5f * u, 13.5f * u, room, look.ink, Paint.Align.CENTER);
        }
    }

    private void slider(Canvas canvas, int at, String picture, float wanted) {
        double now = Slider.now();
        Glide slide = slides[at];
        slide.go(wanted, now);
        float u = unit(), round = 5.5f * u, share = Shapes.clamp(slide.at(now), 0, 1), kick = slide.kick(now);
        RectF line = track(at);
        boolean chosen = row == at;
        if (slide.moves(now)) postInvalidateOnAnimation();
        Slider bar = Slider.of(look, u, line.width(), line.height(), this::invalidate);
        line.offset(3 * u * slide.shake(now), 0);
        if (bar == null) look.icon(canvas, picture, line.left - 57 * u, line.centerY(), 22 * u, look.ink);
        else bar.sign(canvas, picture, at == 0, line.left - 57 * u, line.centerY(), 22 * u, kick);
        if (at == 1 && !android.provider.Settings.System.canWrite(service)) {
            // One large key instead of a slider that would do nothing. Every press opens Android's page.
            RectF key = new RectF(line.left - 36 * u, line.centerY() - 14 * u, line.right + 90 * u, line.centerY() + 14 * u);
            if (chosen) look.lit(canvas, key, 14 * u, u);
            else look.tile(canvas, key, 14 * u, look.row, u);
            look.text(canvas, "Let Cartigan change the brightness", key.centerX(), key.centerY(), 13 * u, key.width() - 20 * u,
                    look.ink, Paint.Align.CENTER);
            return;
        }
        for (int end = -1; end <= 1; end += 2) {
            float x = end < 0 ? line.left - 22 * u : line.right + 22 * u, half = (held == end && chosen ? 12.6f : 14) * u;
            look.tile(canvas, new RectF(x - half, line.centerY() - half, x + half, line.centerY() + half), half, look.disc, u);
            look.icon(canvas, end < 0 ? "minus" : "plus", x, line.centerY(), 15 * u, look.ink);
        }
        if (chosen) look.lit(canvas, line, round, u);
        if (bar != null) bar.draw(canvas, line.left, line.top, share, kick, chosen);
        look.text(canvas, Math.round(share * 100) + "%", line.right + 88 * u, line.centerY(), (13 + 1.4f * kick) * u, 46 * u, look.ink, Paint.Align.RIGHT);
    }
}

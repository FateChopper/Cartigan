package dev.thor.cartigan;

import android.accessibilityservice.AccessibilityService;
import android.animation.ValueAnimator;
import android.content.Context;
import android.content.Intent;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.PixelFormat;
import android.graphics.PorterDuff;
import android.graphics.PorterDuffColorFilter;
import android.graphics.RectF;
import android.graphics.Typeface;
import android.media.AudioManager;
import android.view.Display;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.WindowManager;
import android.view.animation.DecelerateInterpolator;
import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.nio.file.Files;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/**
 * What the AYN button opens on top of any app or game: volume, brightness and seven keys. It looks
 * like the strip that Rust draws on Cartigan's own pages, see ayn.rs, but needs nothing of Cartigan
 * to run. While it is open the buttons belong to it, and the game keeps running below.
 */
final class QuickMenu extends View {
    /** Seconds without a touch until it leaves by itself. */
    private static final long STAYS = 15_000;
    private static final int KEYS = 2, SLOW = 330, FAST = 90;
    private static final String[] ICONS = {"home", "wifi", "bluetooth", "quiet", "screenshot", "recents", "sleep"};
    private static final String[] NAMES = {"Home", "Wi-Fi", "Bluetooth", "Mute", "Capture", "Recents", "Sleep"};
    private static QuickMenu open;
    private static Typeface face;
    private static final Map<String, Bitmap> pictures = new HashMap<>();

    private final AccessibilityService service;
    private final HomeActivity below;
    private final AudioManager audio;
    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.FILTER_BITMAP_FLAG);
    private final int panel, ink, muted, accent, onAccent, edge, groove;
    /** 0 is the volume, 1 the brightness, and 2 the keys. */
    private int row, key, held, dragged = -1;
    /** The keys that went down while it was open. The game gets the end of every other one. */
    private final java.util.Set<Integer> down = new java.util.HashSet<>();
    /** The stick has been at rest, so what it does now is meant for this. */
    private boolean calmX, calmY;
    private boolean moved, started;
    private float shown, light;
    private int quietFrom;
    private boolean leaving;
    private final Runnable leave = this::close;
    private final Runnable look = new Runnable() {
        @Override public void run() {
            // The volume buttons work as always, and the bars follow them.
            if (dragged < 0) light = share(Light.level(service));
            invalidate();
            postDelayed(this, 250);
        }
    };
    private final Runnable again = new Runnable() {
        @Override public void run() {
            if (held == 0) return;
            if (!step(held)) removeCallbacks(this);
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
        return open != null && open.take(event);
    }

    static void drop() {
        if (open != null) open.gone();
    }

    private QuickMenu(Context context, AccessibilityService service, HomeActivity below) {
        super(context);
        this.service = service;
        this.below = below;
        audio = service.getSystemService(AudioManager.class);
        light = share(Light.level(service));
        String theme = theme(service);
        boolean bright = theme.equals("Light"), black = theme.equals("Amoled");
        panel = bright ? 0xfffcffff : black ? 0xff292d32 : 0xff172c47;
        ink = bright ? 0xff1c413e : 0xfff6ffff;
        muted = bright ? 0xff50736e : black ? 0xffbec7cb : 0xffbcd4ef;
        accent = bright ? 0xff006c62 : black ? 0xffa9e6de : 0xff62f6dc;
        onAccent = bright ? Color.WHITE : Color.BLACK;
        edge = bright ? 0xff8bc5bf : black ? 0xff63807f : 0xff39878a;
        groove = bright ? 0xffcfe6e2 : black ? 0xff454c53 : 0xff2b4c66;
        if (face == null) {
            try {
                face = Typeface.createFromAsset(service.getAssets(), "Nunito-Bold.ttf");
            } catch (RuntimeException missing) {
                face = Typeface.DEFAULT_BOLD;
            }
        }
        paint.setTypeface(face);
        setFocusable(true);
        setFocusableInTouchMode(true);
        setContentDescription("Quick menu");
        stay();
        post(look);
    }

    /** The theme that the player chose, from Cartigan's own file. */
    private static String theme(Context context) {
        try {
            String text = new String(Files.readAllBytes(new File(context.getFilesDir(), "prefs.json").toPath()), java.nio.charset.StandardCharsets.UTF_8);
            for (String name : new String[] {"Light", "Amoled"}) if (text.contains("\"theme\":\"" + name + "\"")) return name;
            return "Dark";
        } catch (IOException none) {
            return "Light";
        }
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
        postDelayed(leave, STAYS);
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
        removeCallbacks(look);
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

    private float loud() {
        int most = Math.max(1, audio.getStreamMaxVolume(AudioManager.STREAM_MUSIC));
        return audio.getStreamVolume(AudioManager.STREAM_MUSIC) / (float) most;
    }

    private void setLoud(int level) {
        int most = audio.getStreamMaxVolume(AudioManager.STREAM_MUSIC);
        try {
            audio.setStreamVolume(AudioManager.STREAM_MUSIC, Math.max(0, Math.min(most, level)), 0);
        } catch (SecurityException quiet) {
            // Do Not Disturb keeps it.
        }
        invalidate();
    }

    /** Returns false at the end, where holding on does nothing more. */
    private boolean step(int way) {
        if (row == 0) {
            int before = audio.getStreamVolume(AudioManager.STREAM_MUSIC);
            setLoud(before + way);
            if (audio.getStreamVolume(AudioManager.STREAM_MUSIC) == before) return false;
        } else if (row == 1) {
            int level = Light.level(service);
            if (way < 0 ? level <= 1 : level >= 255) return false;
            float to = Math.round(light * 20 + way) / 20f;
            // The first levels are far apart for the eye, so a step is never less than one of them.
            setLight(way < 0 ? Math.min(to, share(level - 1)) : Math.max(to, share(level + 1)));
        } else {
            int next = Math.max(0, Math.min(ICONS.length - 1, key + way));
            if (next == key) return false;
            key = next;
            invalidate();
        }
        stay();
        return true;
    }

    private void mute() {
        int now = audio.getStreamVolume(AudioManager.STREAM_MUSIC);
        if (now > 0) quietFrom = now;
        int back = quietFrom > 0 ? quietFrom : audio.getStreamMaxVolume(AudioManager.STREAM_MUSIC) / 2;
        setLoud(now > 0 ? 0 : back);
    }

    /** An app stands over Cartigan's lower half, so the first key brings that back. */
    private boolean covers() {
        return below != null && below.isBeside();
    }

    private void use(int which) {
        stay();
        key = which;
        if (which == 3) {
            mute();
            return;
        }
        // It is not part of a picture, and gives the buttons back before anything opens.
        gone();
        switch (which) {
            case 0 -> {
                if (covers()) below.cover();
                else home();
            }
            case 1 -> start(new Intent(android.provider.Settings.Panel.ACTION_WIFI));
            case 2 -> start(new Intent(android.provider.Settings.ACTION_BLUETOOTH_SETTINGS));
            case 4 -> AynKeys.perform("screenshot");
            case 5 -> AynKeys.perform("recents");
            default -> AynKeys.perform("sleep");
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

    // Input -------------------------------------------------------------------------------------

    private void hold(int way) {
        if (held == way) return;
        held = way;
        removeCallbacks(again);
        if (way == 0 || leaving) return;
        stay();
        if (step(way)) postDelayed(again, SLOW);
    }

    private void move(int way) {
        row = Math.max(0, Math.min(KEYS, row + way));
        stay();
        invalidate();
    }

    private boolean take(KeyEvent event) {
        int code = event.getKeyCode();
        boolean known = KeyEvent.isGamepadButton(code) || switch (code) {
            case KeyEvent.KEYCODE_DPAD_LEFT, KeyEvent.KEYCODE_DPAD_RIGHT, KeyEvent.KEYCODE_DPAD_UP, KeyEvent.KEYCODE_DPAD_DOWN,
                    KeyEvent.KEYCODE_ENTER, KeyEvent.KEYCODE_DPAD_CENTER, KeyEvent.KEYCODE_BACK, KeyEvent.KEYCODE_ESCAPE -> true;
            default -> false;
        };
        // Home, power and the volume buttons work as always.
        if (!known) return false;
        if (event.getAction() != KeyEvent.ACTION_DOWN) {
            // Whoever saw it go down also sees it come up.
            if (!down.remove(code)) return false;
            if (code == KeyEvent.KEYCODE_DPAD_LEFT || code == KeyEvent.KEYCODE_DPAD_RIGHT) hold(0);
            // On the way up, so the game doesn't get half of the press.
            if (code == KeyEvent.KEYCODE_BUTTON_B || code == KeyEvent.KEYCODE_BACK || code == KeyEvent.KEYCODE_ESCAPE) close();
            return true;
        }
        if (event.getRepeatCount() > 0) return down.contains(code);
        down.add(code);
        if (leaving) return true;
        switch (code) {
            case KeyEvent.KEYCODE_DPAD_LEFT -> hold(-1);
            case KeyEvent.KEYCODE_DPAD_RIGHT -> hold(1);
            case KeyEvent.KEYCODE_DPAD_UP -> move(-1);
            case KeyEvent.KEYCODE_DPAD_DOWN -> move(1);
            case KeyEvent.KEYCODE_BUTTON_A, KeyEvent.KEYCODE_ENTER, KeyEvent.KEYCODE_DPAD_CENTER -> press();
            default -> { }
        }
        return true;
    }

    private void press() {
        stay();
        if (row == 0) mute();
        else if (row == 1) setLight(light > 0.15f ? 0.1f : 0.7f);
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
                for (int at = 0; at < KEYS; at++) {
                    RectF line = track(at);
                    if (Math.abs(y - line.centerY()) > 17 * unit()) continue;
                    row = at;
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
                invalidate();
            }
            case MotionEvent.ACTION_MOVE -> { if (dragged >= 0) slide(x); }
            case MotionEvent.ACTION_UP -> {
                boolean free = dragged < 0 && held == 0;
                dragged = -1;
                hold(0);
                if (free && row == KEYS && keyAt(x, y) == key) use(key);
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
        // The lower screen is narrower, so there it takes the whole width.
        boolean narrow = getWidth() < 1.4f * getHeight();
        return narrow ? getWidth() / 418f : 1.14f * Math.min(getWidth() / 701f, getHeight() / 394f);
    }

    private RectF sheet() {
        float u = unit(), wide = Math.min(388 * u, getWidth() - 16 * u), left = (getWidth() - wide) / 2, top = 10 * u;
        return new RectF(left, top, left + wide, top + 163 * u);
    }

    private RectF track(int at) {
        RectF sheet = sheet();
        float u = unit(), top = sheet.top + (22 + 35 * at) * u;
        return new RectF(sheet.left + 84 * u, top, sheet.right - 100 * u, top + 11 * u);
    }

    private RectF place(int at) {
        RectF sheet = sheet();
        float u = unit(), slot = (sheet.width() - 20 * u) / ICONS.length, left = sheet.left + 10 * u + at * slot;
        return new RectF(left, sheet.top + 85 * u, left + slot, sheet.top + 157 * u);
    }

    private void fill(Canvas canvas, RectF rect, float round, int color) {
        paint.setColor(color);
        canvas.drawRoundRect(rect, round, round, paint);
    }

    private void icon(Canvas canvas, String name, float x, float y, float side, int color) {
        Bitmap picture = pictures.computeIfAbsent(name, which -> {
            try (InputStream in = service.getAssets().open("quick/" + which + ".png")) {
                return BitmapFactory.decodeStream(in);
            } catch (IOException missing) {
                return null;
            }
        });
        if (picture == null) return;
        paint.setColor(Color.WHITE);
        paint.setColorFilter(new PorterDuffColorFilter(color, PorterDuff.Mode.SRC_IN));
        canvas.drawBitmap(picture, null, new RectF(x - side / 2, y - side / 2, x + side / 2, y + side / 2), paint);
        paint.setColorFilter(null);
    }

    private void text(Canvas canvas, String text, float x, float y, float size, float room, int color, Paint.Align align) {
        paint.setTextAlign(align);
        paint.setTextSize(size);
        float wide = paint.measureText(text);
        if (wide > room) paint.setTextSize(size * room / wide);
        paint.setColor(color);
        canvas.drawText(text, x, y - (paint.ascent() + paint.descent()) / 2, paint);
    }

    @Override protected void onDraw(Canvas canvas) {
        float u = unit();
        canvas.drawColor(Color.argb((int) (87 * shown), 10, 22, 38));
        RectF sheet = sheet();
        canvas.save();
        canvas.translate(0, (shown - 1) * (sheet.height() + 26 * u));
        paint.setShadowLayer(14 * u, 0, 5 * u, 0x57000000);
        fill(canvas, sheet, 24 * u, panel);
        paint.clearShadowLayer();
        boolean quiet = loud() == 0;
        slider(canvas, 0, quiet ? "quiet" : "loud", loud());
        slider(canvas, 1, "sun", light);
        for (int at = 0; at < ICONS.length; at++) {
            RectF slot = place(at);
            boolean chosen = row == KEYS && key == at, back = at == 0 && covers();
            float x = slot.centerX(), y = slot.top + 24 * u;
            if (chosen) fill(canvas, new RectF(x - 22 * u, y - 22 * u, x + 22 * u, y + 22 * u), 22 * u, accent);
            String picture = back ? "close" : at == 3 && quiet ? "loud" : ICONS[at];
            icon(canvas, picture, x, y, 24 * u, chosen ? onAccent : ink);
            String name = back ? "Close app" : at == 3 && quiet ? "Sound on" : NAMES[at];
            text(canvas, name, x, y + 33 * u, 11.2f * u, slot.width() - 2 * u, chosen ? ink : muted, Paint.Align.CENTER);
        }
        canvas.restore();
    }

    private void slider(Canvas canvas, int at, String picture, float share) {
        float u = unit(), round = 5.5f * u;
        RectF line = track(at);
        boolean chosen = row == at;
        icon(canvas, picture, line.left - 57 * u, line.centerY(), 22 * u, ink);
        for (int end = -1; end <= 1; end += 2) {
            float x = end < 0 ? line.left - 22 * u : line.right + 22 * u, half = (held == end && chosen ? 12.6f : 14) * u;
            fill(canvas, new RectF(x - half, line.centerY() - half, x + half, line.centerY() + half), half, groove);
            icon(canvas, end < 0 ? "minus" : "plus", x, line.centerY(), 15 * u, ink);
        }
        fill(canvas, line, round, groove);
        float x = line.left + round + (line.width() - 2 * round) * share;
        if (share > 0) fill(canvas, new RectF(line.left, line.top, x + round, line.bottom), round, accent);
        float half = (chosen ? 11.5f : 10) * u;
        RectF knob = new RectF(x - half, line.centerY() - half, x + half, line.centerY() + half);
        paint.setShadowLayer(3 * u, 0, 1.8f * u, 0x4d000000);
        fill(canvas, knob, half, Color.WHITE);
        paint.clearShadowLayer();
        paint.setStyle(Paint.Style.STROKE);
        paint.setStrokeWidth(0.9f * u);
        fill(canvas, knob, half, edge);
        paint.setStyle(Paint.Style.FILL);
        float dot = half * 0.36f;
        fill(canvas, new RectF(x - dot, line.centerY() - dot, x + dot, line.centerY() + dot), dot, chosen ? accent : edge);
        text(canvas, Math.round(share * 100) + "%", line.right + 88 * u, line.centerY(), 13 * u, 46 * u, ink, Paint.Align.RIGHT);
    }
}

package dev.thor.cartigan;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.RectF;
import android.media.AudioManager;
import android.os.SystemClock;
import android.text.InputType;
import android.util.SparseArray;
import android.view.HapticFeedbackConstants;
import android.view.MotionEvent;
import android.view.View;
import android.view.inputmethod.EditorInfo;
import java.util.Locale;

/** How the keyboard looks and moves: the one of typing.rs, for other apps. */
final class Keys extends View {
    static final char SHIFT = '\u000e', SIGNS = '\u000f', LEFT = '\u0011', RIGHT = '\u0012', ERASE = '\b', DONE = '\n';
    private static final String LAST = "\u000f,\u0011 \u0012.\n";
    /** The first one of each is the plain one. */
    private static final String[] ACCENTS = {"aáàâäãåæ", "cç", "eéèêë", "iíìîï", "nñ", "oóòôöõøœ", "sß", "uúùûü", "yýÿ"};
    private static final int WIDE = 58;
    /** Above the keys: the text and three bubbles. On a screen of its own there are hints below. */
    private static final int HIGH = 54, STRIP = 50, CARD = 104, FOOT = 40, WORDS = 46;
    private static final int[] COLORS = {0xff3f97f0, 0xff8f7bf0, 0xff64748b};
    private static final long WAIT = 420, AGAIN = 55, HOLD = 380, SHOWN = 420;
    private static final String[] TOOLS = {"screens", "keyboard", "down"};
    private static final String[][] HINTS = {{"A", "Type"}, {"X", "Delete"}, {"Y", "Space"}, {"L2", "Signs"}, {"R2", "Shift"}, {"B", "Close"}};

    /** Who gets the text. */
    interface Owner {
        void type(String text);
        void erase();
        void cursor(int way);
        void accent();
        void done();
        String doneName();
        /** What the field is for, or whose it is. */
        String hint();
        void hide();
        void change();
        void moveAway();
        boolean canMove();
        /** Puts a suggested word in place of the unfinished one. */
        void take(String word);
        /** See `Haptics.key`. */
        void feel(int kind, float force, int touch, int strength);
    }

    /** One finger, or the last press of one. */
    private static final class Press {
        final int row, column;
        final char key;
        final long from = SystemClock.uptimeMillis();
        boolean spent;
        Press(int row, int column, char key) {
            this.row = row;
            this.column = column;
            this.key = key;
        }
    }

    private final Owner owner;
    /** Whether the whole lower screen is for it. */
    private final boolean alone;
    private final Look look;
    private final Paint paint;
    private final SparseArray<Press> fingers = new SparseArray<>();
    /** The last keys and when they went down. */
    private final char[] struck = new char[6];
    private final long[] times = new long[6];
    private int at;
    /** 0 for off, 1 for one letter, 2 for locked. */
    private int shift;
    private boolean signs, sentence, secret, canMove;
    /** The player wants a small letter although a sentence begins. */
    private boolean small;
    /** The keys that show and where they are, for as long as nothing changes them. */
    private String[] page;
    private RectF[][] places;
    private final RectF box = new RectF();
    private int row = 1, column;
    /** The frame goes away for fingers. */
    private boolean framed = true;
    private final float[] frame = new float[4];
    private long framedAt;
    private String done = "Enter", hint = "";
    /** Around the cursor. Never kept anywhere else. */
    private String before, after;
    /** Whether this field may have suggestions, and the ones that show in the row above the keys. */
    private boolean helps;
    private String[] words = {};
    /** The word under a finger, and where the frame was before it went up to them. */
    private int touched = -1, toucher = -1, homeRow = 1, homeColumn;
    /** The accents over a held letter, and which one the finger is on. */
    private String accents;
    private Press lettered;
    private int accented;
    private int tool = -1;
    /** The finger that waits for the accents, and the one that keeps deleting. */
    private Press holder, eraser;
    private final Runnable erasing = new Runnable() {
        @Override public void run() {
            if (eraser == null) return;
            strike(ERASE);
            postDelayed(this, AGAIN);
        }
    };
    private final Runnable held = this::offerAccents;

    Keys(Context context, Owner owner, boolean alone) {
        super(context);
        this.owner = owner;
        this.alone = alone;
        look = new Look(context);
        paint = look.paint;
        setContentDescription("Cartigan keyboard");
    }

    /** For a new text field. */
    void begin(EditorInfo field) {
        shift = 0;
        small = false;
        renew();
        int type = field.inputType & InputType.TYPE_MASK_CLASS, kind = field.inputType & InputType.TYPE_MASK_VARIATION;
        signs = false;
        secret = type == InputType.TYPE_CLASS_TEXT && (kind == InputType.TYPE_TEXT_VARIATION_PASSWORD
                || kind == InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD || kind == InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD)
                || type == InputType.TYPE_CLASS_NUMBER && kind == InputType.TYPE_NUMBER_VARIATION_PASSWORD;
        // Numbers start on their own row.
        row = type == InputType.TYPE_CLASS_NUMBER || type == InputType.TYPE_CLASS_PHONE || type == InputType.TYPE_CLASS_DATETIME ? 0 : 1;
        column = 0;
        done = owner.doneName();
        words = new String[0];
        boolean wanted = helps(field);
        if (wanted != helps) requestLayout();
        helps = wanted;
        hint = owner.hint();
        before = after = null;
        canMove = owner.canMove();
        frame[2] = 0;
        release();
        invalidate();
    }

    /** Only for sentences: not for passwords, addresses, numbers or where the app doesn't want it. */
    static boolean helps(EditorInfo field) {
        if ((field.inputType & InputType.TYPE_MASK_CLASS) != InputType.TYPE_CLASS_TEXT
                || (field.inputType & (InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS | InputType.TYPE_TEXT_FLAG_AUTO_COMPLETE)) != 0) return false;
        return switch (field.inputType & InputType.TYPE_MASK_VARIATION) {
            case InputType.TYPE_TEXT_VARIATION_PASSWORD, InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD, InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD,
                    InputType.TYPE_TEXT_VARIATION_URI, InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS, InputType.TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS,
                    InputType.TYPE_TEXT_VARIATION_FILTER, InputType.TYPE_TEXT_VARIATION_PERSON_NAME, InputType.TYPE_TEXT_VARIATION_POSTAL_ADDRESS -> false;
            default -> true;
        };
    }

    void words(String[] next) {
        if (java.util.Arrays.equals(words, next)) return;
        words = next;
        touched = -1;
        if (row < 0) {
            if (words.length == 0) goHome();
            else column = Math.min(column, words.length - 1);
        }
        invalidate();
    }

    private void goHome() {
        row = homeRow;
        column = homeColumn;
        clamp();
    }

    /** Like Cartigan's own keyboard, with its settings. The set of before has Android's own beat. */
    private void feel(int android) {
        if (!look.felt) return;
        boolean firm = android == HapticFeedbackConstants.LONG_PRESS;
        if (look.touch == Haptics.BEFORE) performHapticFeedback(android);
        else owner.feel(firm ? Haptics.CLICK : Haptics.TICK, firm ? 0.85f : 0.6f, look.touch, look.strength);
    }

    /** Takes a suggestion, if there is one in that place. */
    void take(int index) {
        if (index < 0 || index >= words.length) return;
        feel(HapticFeedbackConstants.KEYBOARD_TAP);
        String word = words[index];
        if (row < 0) goHome();
        framedAt = SystemClock.uptimeMillis();
        words = new String[0];
        invalidate();
        owner.take(word);
    }

    /** The app starts the same field again. Whatever the player set stays. */
    void refresh() {
        done = owner.doneName();
        canMove = owner.canMove();
        invalidate();
    }

    /** What stands around the cursor, only to be looked at. Null for an app that doesn't tell. */
    void text(CharSequence before, CharSequence after) {
        String first = line(before), last = line(after);
        if (java.util.Objects.equals(first, this.before) && java.util.Objects.equals(last, this.after)) return;
        this.before = first;
        this.after = last;
        invalidate();
    }

    /** Lines become one, and a password becomes dots. */
    private String line(CharSequence text) {
        if (text == null) return null;
        String own = text.toString();
        return secret ? "\u2022".repeat(own.codePointCount(0, own.length())) : own.replace('\n', ' ');
    }

    void capital(boolean wanted) {
        if (sentence == wanted) return;
        sentence = wanted;
        invalidate();
    }

    static String accentAfter(char letter) {
        String small = String.valueOf(letter).toLowerCase(Locale.ROOT);
        for (String line : ACCENTS) {
            int at = line.indexOf(small);
            if (at < 0) continue;
            String next = String.valueOf(line.charAt((at + 1) % line.length()));
            return Character.isUpperCase(letter) ? large(next) : next;
        }
        return null;
    }

    /** Some letters have no single capital. */
    private static String large(String letter) {
        String large = letter.toUpperCase(Locale.ROOT);
        return large.length() == letter.length() ? large : letter;
    }

    private String[] rows() {
        if (page == null) page = signs();
        return page;
    }

    /** Other keys, or in other places. */
    private void renew() {
        page = null;
        places = null;
    }

    private String[] signs() {
        if (signs && shift == 0) return new String[] {"1234567890", "!?@#%&*()/", "-+=_:;'\"~|", "\u000e<>[]€$^\b", LAST};
        if (signs) return new String[] {"áàâäãåæçñß", "éèêëíìîïýÿ", "óòôöõøœúùû", "\u000eü¿¡°£¥…\b", LAST};
        String[] own = switch (look.letters) {
            case "Qwertz" -> new String[] {"qwertzuiop", "asdfghjkl", "\u000eyxcvbnm\b"};
            case "Azerty" -> new String[] {"azertyuiop", "qsdfghjklm", "\u000ewxcvbn'\b"};
            case "Alphabet" -> new String[] {"abcdefghij", "klmnopqrs", "\u000etuvwxyz\b"};
            default -> new String[] {"qwertyuiop", "asdfghjkl", "\u000ezxcvbnm\b"};
        };
        return new String[] {"1234567890", own[0], own[1], own[2], LAST};
    }

    private boolean large() {
        return !signs && (shift > 0 || sentence && !small);
    }

    private String shown(char key) {
        return large() ? large(String.valueOf(key)) : String.valueOf(key);
    }

    // Keys --------------------------------------------------------------------------------------

    /** Presses a key, by whatever means. */
    void strike(char key) {
        at = (at + 1) % struck.length;
        struck[at] = key;
        times[at] = SystemClock.uptimeMillis();
        feel(HapticFeedbackConstants.KEYBOARD_TAP);
        int sound = key == ERASE ? AudioManager.FX_KEYPRESS_DELETE : key == DONE ? AudioManager.FX_KEYPRESS_RETURN
                : key == ' ' ? AudioManager.FX_KEYPRESS_SPACEBAR : AudioManager.FX_KEYPRESS_STANDARD;
        getContext().getSystemService(AudioManager.class).playSoundEffect(sound);
        switch (key) {
            case SHIFT -> {
                if (signs) shift = 1 - Math.min(1, shift);
                else if (sentence && shift == 0 && !small) small = true;
                else {
                    shift = small ? 2 : (shift + 1) % 3;
                    small = false;
                }
                renew();
                clamp();
            }
            case SIGNS -> {
                signs = !signs;
                shift = 0;
                small = false;
                renew();
                clamp();
            }
            case LEFT -> owner.cursor(-1);
            case RIGHT -> owner.cursor(1);
            case ERASE -> owner.erase();
            case DONE -> owner.done();
            default -> write(shown(key));
        }
        invalidate();
    }

    private void write(String text) {
        if (shift == 1 && !signs) shift = 0;
        small = false;
        owner.type(text);
    }

    /** The key under the frame. The first press of a button only shows the frame. */
    void press() {
        if (!framed) {
            show();
            return;
        }
        if (row < 0) take(column);
        else strike(rows()[row].charAt(column));
    }

    private void show() {
        framed = true;
        frame[2] = 0;
        invalidate();
    }

    void move(int x, int y) {
        if (!framed) {
            show();
            return;
        }
        String[] rows = rows();
        if (row < 0) {
            if (y > 0) goHome();
            else column = Math.max(0, Math.min(words.length - 1, column + x));
            framedAt = SystemClock.uptimeMillis();
            invalidate();
            return;
        }
        if (row == 0 && y < 0 && words.length > 0) {
            homeRow = row;
            homeColumn = column;
            float from = key(row, column).centerX();
            row = -1;
            column = from < word(0).right ? 0 : from < word(1).right ? 1 : 2;
            column = Math.min(column, words.length - 1);
            framedAt = SystemClock.uptimeMillis();
            invalidate();
            return;
        }
        if (x != 0) column = Math.max(0, Math.min(rows[row].length() - 1, column + x));
        int next = Math.max(0, Math.min(rows.length - 1, row + y));
        if (next != row) {
            // Between rows the finger stays where it is, whatever the keys are called there.
            float from = key(row, column).centerX(), best = Float.MAX_VALUE;
            row = next;
            for (int i = 0; i < rows[next].length(); i++) {
                float away = Math.abs(key(next, i).centerX() - from);
                if (away < best) {
                    best = away;
                    column = i;
                }
            }
        }
        framedAt = SystemClock.uptimeMillis();
        invalidate();
    }

    private void clamp() {
        if (row >= 0) column = Math.min(column, rows()[row].length() - 1);
    }

    // Measures, in the units of layout.rs -------------------------------------------------------

    private float unit = 1, high = HIGH, first = STRIP;

    @Override protected void onMeasure(int width, int height) {
        int wide = MeasureSpec.getSize(width), most = getResources().getDisplayMetrics().heightPixels;
        if (alone) {
            int whole = MeasureSpec.getMode(height) == MeasureSpec.UNSPECIFIED ? most : MeasureSpec.getSize(height);
            int above = CARD + (helps ? WORDS : 0);
            // The keys get whatever the text and the hints leave.
            unit = Math.min(wide / 596f, whole / (5f * HIGH + above + FOOT));
            first = above;
            high = Math.min(78, (whole / unit - above - FOOT) / 5);
            renew();
            setMeasuredDimension(wide, whole);
            return;
        }
        first = STRIP + (helps ? WORDS : 0);
        float all = 5 * HIGH + first + 12;
        unit = Math.min(wide / 596f, 0.7f * most / all);
        // Over an app on the same screen it leaves half of that.
        if (wide > 1.4f * most) unit = Math.min(unit, 0.52f * most / all);
        renew();
        setMeasuredDimension(wide, Math.round(unit * all));
    }

    @Override protected void onSizeChanged(int width, int height, int before, int beforeHigh) {
        renew();
    }

    private static float wide(char key) {
        return switch (key) {
            case SHIFT, SIGNS, ERASE, DONE -> 1.5f;
            case ' ' -> 3;
            default -> 1;
        };
    }

    private RectF key(int row, int column) {
        if (places == null) {
            String[] rows = rows();
            places = new RectF[rows.length][];
            for (int r = 0; r < rows.length; r++) {
                places[r] = new RectF[rows[r].length()];
                for (int c = 0; c < places[r].length; c++) places[r][c] = measure(rows[r], r, c);
            }
        }
        return places[row][column];
    }

    private RectF measure(String keys, int row, int column) {
        float whole = 0, before = 0;
        for (int i = 0; i < keys.length(); i++) {
            if (i < column) before += wide(keys.charAt(i));
            whole += wide(keys.charAt(i));
        }
        float w = WIDE * unit, left = (getWidth() - whole * w) / 2 + before * w, top = (first + row * high) * unit, gap = 3 * unit;
        return new RectF(left + gap, top + gap, left + wide(keys.charAt(column)) * w - gap, top + high * unit - gap);
    }

    /** One of three places in the row above the keys. */
    private RectF word(int index) {
        float left = getWidth() / 2f - 5 * WIDE * unit, w = 10 * WIDE * unit / 3, gap = 3 * unit, top = (first - WORDS) * unit;
        return new RectF(left + index * w + gap, top + gap, left + (index + 1) * w - gap, top + WORDS * unit - gap);
    }

    private RectF tool(int index) {
        // As large as the bubbles of HOME, or a little smaller over an app.
        float half = (alone ? 24 : 18) * unit, step = 2 * half + 8 * unit;
        float x = getWidth() / 2f + 5 * WIDE * unit - 3 * unit - half - (TOOLS.length - 1 - index) * step, y = (alone ? 52 : 26) * unit;
        return new RectF(x - half, y - half, x + half, y + half);
    }

    private RectF accent(int index) {
        RectF base = key(lettered.row, lettered.column);
        float w = 46 * unit, whole = w * accents.length();
        float left = Math.max(4 * unit, Math.min(getWidth() - whole - 4 * unit, base.centerX() - w / 2));
        float top = Math.max(2 * unit, base.top - 58 * unit);
        return new RectF(left + index * w, top, left + (index + 1) * w, top + 52 * unit);
    }

    // Fingers -----------------------------------------------------------------------------------

    @Override public boolean onTouchEvent(MotionEvent event) {
        int index = event.getActionIndex(), id = event.getPointerId(index);
        float x = event.getX(index), y = event.getY(index);
        switch (event.getActionMasked()) {
            case MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> {
                framed = false;
                // A fast typist's first finger is still down.
                for (int i = 0; i < fingers.size(); i++) finish(fingers.valueAt(i));
                down(id, x, y);
            }
            case MotionEvent.ACTION_MOVE -> {
                int own = lettered == null ? -1 : event.findPointerIndex(fingers.keyAt(Math.max(0, fingers.indexOfValue(lettered))));
                if (own >= 0) {
                    RectF first = accent(0);
                    accented = Math.max(0, Math.min(accents.length() - 1, (int) ((event.getX(own) - first.left) / first.width())));
                }
            }
            case MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP -> {
                Press press = fingers.get(id);
                if (press != null) finish(press);
                fingers.remove(id);
                if (tool >= 0 && tool(tool).contains(x, y)) use(tool);
                tool = -1;
                if (id == toucher) {
                    if (touched >= 0 && word(touched).contains(x, y)) take(touched);
                    touched = toucher = -1;
                }
            }
            case MotionEvent.ACTION_CANCEL -> release();
            default -> { }
        }
        invalidate();
        return true;
    }

    private void down(int id, float x, float y) {
        for (int i = 0; i < TOOLS.length; i++) if (tool(i).contains(x, y) && (i > 0 || canMove)) tool = i;
        for (int i = 0; i < words.length; i++) {
            if (!word(i).contains(x, y)) continue;
            touched = i;
            toucher = id;
            return;
        }
        if (tool >= 0 || y < (first - 4) * unit) return;
        String[] rows = rows();
        int hit = Math.max(0, Math.min(rows.length - 1, (int) ((y / unit - first) / high)));
        // The gaps between keys belong to the nearest one.
        float best = Float.MAX_VALUE;
        int over = 0;
        for (int i = 0; i < rows[hit].length(); i++) {
            RectF key = key(hit, i);
            float away = Math.max(0, Math.max(key.left - x, x - key.right));
            if (away < best) {
                best = away;
                over = i;
            }
        }
        if (best > WIDE * unit) return;
        Press press = new Press(hit, over, rows[hit].charAt(over));
        fingers.put(id, press);
        if (press.key == ERASE) {
            press.spent = true;
            strike(ERASE);
            eraser = press;
            postDelayed(erasing, WAIT);
        } else if (press.key == LEFT || press.key == RIGHT || press.key == SHIFT || press.key == SIGNS) {
            press.spent = true;
            strike(press.key);
        } else {
            holder = press;
            postDelayed(held, HOLD);
        }
    }

    /** A letter counts when the finger leaves it. */
    private void finish(Press press) {
        if (press == eraser) {
            eraser = null;
            removeCallbacks(erasing);
        }
        if (press == holder) {
            holder = null;
            removeCallbacks(held);
        }
        if (press.spent) return;
        press.spent = true;
        if (press == lettered) {
            String chosen = accents.substring(accented, accented + 1);
            boolean large = large();
            accents = null;
            lettered = null;
            write(large ? large(chosen) : chosen);
        } else strike(press.key);
    }

    void release() {
        eraser = holder = null;
        removeCallbacks(erasing);
        removeCallbacks(held);
        fingers.clear();
        accents = null;
        lettered = null;
        tool = touched = toucher = -1;
    }

    private void offerAccents() {
        Press press = holder;
        // Nobody else sees what goes into a password.
        if (press == null || signs || secret) return;
        for (String line : ACCENTS) {
            if (press.spent || line.charAt(0) != press.key) continue;
            accents = line;
            lettered = press;
            accented = 0;
            feel(HapticFeedbackConstants.LONG_PRESS);
            invalidate();
        }
    }

    private void use(int which) {
        switch (which) {
            case 0 -> owner.moveAway();
            case 1 -> owner.change();
            default -> owner.hide();
        }
    }

    @Override protected void onDetachedFromWindow() {
        release();
        super.onDetachedFromWindow();
    }

    // Picture -----------------------------------------------------------------------------------

    private float held(char key) {
        for (int i = 0; i < fingers.size(); i++) if (fingers.valueAt(i).key == key) return look.still ? 0 : 1;
        return 0;
    }

    /** Seconds since a key went down, or -1 if that shows no more. */
    private float since(char key, long now) {
        long last = 0;
        for (int i = 0; i < struck.length; i++) if (struck[i] == key) last = Math.max(last, times[i]);
        return look.still || now - last > SHOWN ? -1 : (now - last) / 1000f;
    }

    /** Down at once, and back with a little too much. */
    private float deep(char key, long now) {
        float own = held(key), since = since(key, now);
        return since < 0 ? own : Math.max(own, (float) (Math.exp(-9 * since) * Math.cos(17 * since)));
    }

    /** How much of the letter above a key shows. */
    private float seen(char key, long now) {
        float own = held(key), since = since(key, now);
        if (since < 0) return own;
        float fades = 1 - Math.max(0, Math.min(1, (since - 0.16f) / 0.14f));
        return Math.max(own, Math.min(1, since / 0.05f) * fades);
    }

    @Override protected void onDraw(Canvas canvas) {
        long now = SystemClock.uptimeMillis();
        float u = unit;
        // A sheet with round corners over an app, and a whole page on its own screen.
        box.set(0, 0, getWidth(), getHeight() + (alone ? 0 : 30 * u));
        look.gradient(canvas, box, alone ? 0 : 24 * u, look.sky, look.ground);
        card(canvas, u);
        tools(canvas, u);
        words(canvas, u);
        if (alone) hints(canvas, u);
        String[] rows = rows();
        for (int r = 0; r < rows.length; r++) for (int c = 0; c < rows[r].length(); c++) key(canvas, rows[r].charAt(c), key(r, c), now, u);
        boolean moving = now - times[at] < SHOWN;
        if (framed) moving |= frame(canvas, now, u);
        // The letters above come last, so no key covers them.
        if (!secret && accents == null) {
            for (int r = 0; r < rows.length; r++) {
                for (int c = 0; c < rows[r].length(); c++) above(canvas, rows[r].charAt(c), key(r, c), now, u);
            }
        }
        if (accents != null) accents(canvas, u);
        if (moving) postInvalidateOnAnimation();
    }

    /** What is written so far, with the cursor in it. */
    private void card(Canvas canvas, float u) {
        float left = getWidth() / 2f - 5 * WIDE * u + 3 * u, right = tool(canMove ? 0 : 1).left - 12 * u;
        RectF place = new RectF(left, (alone ? 16 : 7) * u, right, (alone ? 88 : 45) * u);
        look.cap(canvas, place, (alone ? 20 : 15) * u, 0, false, 0, u);
        float from = left + 16 * u, room = right - from - 16 * u, size = (alone ? 23 : 18) * u, y = place.centerY();
        boolean told = before != null, empty = !told || before.isEmpty() && (after == null || after.isEmpty());
        if (alone && !empty) {
            look.text(canvas, look.fit(hint, 13 * u, room), from, place.top + 19 * u, 13 * u, room, look.muted, Paint.Align.LEFT);
            y = place.top + 47 * u;
        }
        if (empty) {
            look.text(canvas, look.fit(hint, size, room - 8 * u), from + (told ? 8 * u : 0), y, size, room, look.muted, Paint.Align.LEFT);
            if (told) caret(canvas, from, y, size, u);
            return;
        }
        // The start of a long text goes out of sight, so the cursor never does.
        paint.setTextSize(size);
        String first = before;
        int over = first.length() - paint.breakText(first, false, room - 4 * u, null);
        if (over > 0) first = first.substring(Character.isLowSurrogate(first.charAt(over)) ? over + 1 : over);
        float wide = paint.measureText(first);
        look.text(canvas, first, from, y, size, room, look.ink, Paint.Align.LEFT);
        caret(canvas, from + wide, y, size, u);
        if (after == null || after.isEmpty()) return;
        paint.setTextSize(size);
        float rest = room - wide - 4 * u;
        String last = after.substring(0, paint.breakText(after, true, Math.max(0, rest), null));
        if (!last.isEmpty()) look.text(canvas, last, from + wide + 4 * u, y, size, rest, look.ink, Paint.Align.LEFT);
    }

    private void caret(Canvas canvas, float x, float y, float size, float u) {
        look.fill(canvas, new RectF(x + 0.8f * u, y - 0.62f * size, x + 3.2f * u, y + 0.62f * size), 1.2f * u, look.accent);
    }

    private void tools(Canvas canvas, float u) {
        for (int i = canMove ? 0 : 1; i < TOOLS.length; i++) {
            RectF place = tool(i);
            float push = tool == i ? 1 : 0;
            place.inset(0.05f * push * place.width(), 0.05f * push * place.height());
            look.cap(canvas, place, place.height() / 2, COLORS[i], true, push, u);
            look.icon(canvas, TOOLS[i], place.centerX(), place.centerY(), 0.54f * place.height(), Color.WHITE);
        }
    }

    private void words(Canvas canvas, float u) {
        for (int i = 0; i < words.length; i++) {
            RectF place = word(i);
            float push = touched == i ? 1 : 0;
            place.inset(0.02f * push * place.width(), 0.05f * push * place.height());
            look.cap(canvas, place, place.height() / 2, i == 0 ? look.accent : 0, false, push, u);
            float size = 18 * u;
            look.text(canvas, look.fit(words[i], size, place.width() - 24 * u), place.centerX(), place.centerY(), size, place.width() - 24 * u, look.ink, Paint.Align.CENTER);
        }
    }

    /** What the buttons do, spread over the width like the ones of Cartigan. */
    private void hints(Canvas canvas, float u) {
        float y = (first + 5 * high + (getHeight() / u - first - 5 * high) / 2) * u, half = 10.5f * u, size = 14.5f * u, whole = 0;
        paint.setTextSize(size);
        float[] wide = new float[HINTS.length];
        for (int i = 0; i < wide.length; i++) whole += wide[i] = 2 * half + (HINTS[i][0].length() > 1 ? 7 * u : 0) + 5 * u + paint.measureText(HINTS[i][1]);
        float gap = (10 * WIDE * u - 12 * u - whole) / (wide.length - 1), x = getWidth() / 2f - 5 * WIDE * u + 6 * u;
        for (int i = 0; i < wide.length; i++) {
            float badge = 2 * half + (HINTS[i][0].length() > 1 ? 7 * u : 0);
            box.set(x, y - half, x + badge, y + half);
            look.fill(canvas, box, half, look.ink);
            look.text(canvas, HINTS[i][0], x + badge / 2, y, 12.5f * u, badge - 4 * u, look.sky, Paint.Align.CENTER);
            look.text(canvas, HINTS[i][1], x + badge + 5 * u, y, size, 90 * u, look.ink, Paint.Align.LEFT);
            x += wide[i] + gap;
        }
    }

    private void key(Canvas canvas, char key, RectF rect, long now, float u) {
        float deep = deep(key, now), push = Math.max(0, deep);
        int own = switch (key) {
            case SHIFT -> 0xffff9d3c;
            case SIGNS -> 0xff3f97f0;
            case ERASE -> 0xfff2618f;
            case DONE -> look.accent;
            default -> 0;
        };
        boolean full = key == DONE || key == ERASE || key == SHIFT && (shift > 0 || large()) || key == SIGNS && signs;
        // One rectangle for all of them, so a key costs little to draw. It gives way under the thumb.
        RectF top = box;
        top.set(rect);
        top.inset(rect.width() * 0.0275f * deep, rect.height() * 0.0275f * deep);
        top.offset(0, 2.4f * deep * u);
        look.cap(canvas, top, key == DONE ? Math.min(top.height() / 2, 28 * u) : 13 * u, own, full, push, u);
        int ink = own == 0 ? look.ink : key == DONE ? look.onAccent : full ? Color.WHITE : Look.mix(own, look.ink, 0.72f);
        String icon = switch (key) {
            case SHIFT -> shift == 2 ? "check" : "up";
            case LEFT -> "prev";
            case RIGHT -> "next";
            default -> null;
        };
        if (icon != null) {
            look.icon(canvas, icon, top.centerX(), top.centerY(), 25 * u, ink);
            return;
        }
        String label = switch (key) {
            case ' ' -> "Space";
            case ERASE -> "Delete";
            case DONE -> done;
            case SIGNS -> signs ? "ABC" : "?123";
            default -> shown(key);
        };
        look.text(canvas, label, top.centerX(), top.centerY(), (label.length() > 1 ? 17 : alone ? 26 : 23) * u, top.width() - 12 * u, ink, Paint.Align.CENTER);
    }

    private void above(Canvas canvas, char key, RectF rect, long now, float u) {
        if (key < ' ' || key == ' ') return;
        float seen = seen(key, now);
        if (seen <= 0) return;
        float eased = 1 - (1 - seen) * (1 - seen) * (1 - seen), grow = 0.7f + 0.3f * eased;
        float w = rect.width() * 1.24f * grow, h = rect.height() * 1.22f * grow;
        float top = Math.max(2 * u, rect.top - 7 * u - h * eased);
        RectF card = new RectF(rect.centerX() - w / 2, top, rect.centerX() + w / 2, top + h);
        int alpha = Math.round(255 * seen);
        paint.setShadowLayer(8 * u, 0, 3 * u, Color.argb(Math.round(76 * seen), 0, 0, 0));
        look.fill(canvas, card, 14 * u, Look.clear(look.accent, seen));
        paint.clearShadowLayer();
        look.gradient(canvas, card, 14 * u, Look.clear(Look.mix(look.accent, Color.WHITE, 0.24f), seen), Look.clear(look.accent, seen));
        look.text(canvas, shown(key), card.centerX(), card.centerY(), 33 * grow * u, card.width(), look.onAccent & 0xffffff | alpha << 24, Paint.Align.CENTER);
    }

    private void accents(Canvas canvas, float u) {
        RectF first = accent(0), last = accent(accents.length() - 1);
        paint.setShadowLayer(8 * u, 0, 3 * u, 0x4d000000);
        look.fill(canvas, new RectF(first.left - 3 * u, first.top, last.right + 3 * u, first.bottom), 16 * u, look.panel);
        paint.clearShadowLayer();
        for (int i = 0; i < accents.length(); i++) {
            RectF place = accent(i);
            place.inset(3 * u, 4 * u);
            if (i == accented) look.cap(canvas, place, 12 * u, look.accent, true, 0, u);
            String letter = String.valueOf(accents.charAt(i));
            look.text(canvas, large() ? large(letter) : letter, place.centerX(), place.centerY(), 24 * u, place.width(), i == accented ? look.onAccent : look.ink, Paint.Align.CENTER);
        }
    }

    /** The frame runs from key to key. Returns whether it is still on its way. */
    private boolean frame(Canvas canvas, long now, float u) {
        RectF to = row < 0 ? word(column) : key(row, column);
        float[] wanted = {to.left, to.top, to.right, to.bottom};
        float share = look.still ? 1 : Math.min(1, (now - framedAt) / 130f);
        boolean moving = false;
        // Nothing to run from yet.
        if (frame[2] == 0) System.arraycopy(wanted, 0, frame, 0, 4);
        for (int i = 0; i < 4; i++) {
            frame[i] += (wanted[i] - frame[i]) * Math.max(0.35f, share * share);
            if (Math.abs(wanted[i] - frame[i]) < 0.5f) frame[i] = wanted[i];
            else moving = true;
        }
        RectF rect = new RectF(frame[0], frame[1], frame[2], frame[3]);
        rect.inset(-3.6f * u, -3.6f * u);
        paint.setStyle(Paint.Style.STROKE);
        paint.setStrokeWidth(3.2f * u);
        look.fill(canvas, rect, 16.6f * u, Look.CURSOR);
        paint.setStyle(Paint.Style.FILL);
        return moving;
    }
}

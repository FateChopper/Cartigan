package dev.thor.home;

import android.os.Build;
import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.Typeface;
import android.util.DisplayMetrics;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewGroup;
import java.util.function.Consumer;

import static android.view.KeyEvent.*;

/** Cartigan's keyboard surface. Owns the key layout, never the text being edited. */
final class KeyDeck extends ViewGroup {
    private static final String[][] PAGES = {
        {"1234567890", "qwertyuiop", "asdfghjkl", "zxcvbnm."},
        {"1234567890", ";ςερτυθιοπ", "ασδφγηξκλ", "ζχψωβνμ."},
        {"1234567890", "#@_-/+!?=.", "()[]{}:;~", ",%&*<>$|"},
        {"άέήίόύώϊϋΐ", "ΆΈΉΊΌΎΏΪΫΰ", "^\\\u0060\"'€£§°", "·«»…©®×÷"}
    };
    private static final String[] TOOLS = {
        "@symbols", "@language", "@left", " ", "@right", "@switch", "@hide"
    };
    // Bottom-row boundaries in units of one letter key.
    private static final float[] EDGES = {0, 1.4f, 2.6f, 3.6f, 6.7f, 7.7f, 8.9f, 10};
    private static final int DELETE = 29, SHIFT = 30, ENTER = 39;
    private final Cap[] keys = new Cap[40 + TOOLS.length];
    private final Consumer<String> send;
    private final int paper, face, edge, ink, accent, onAccent, tint;
    private final boolean highContrast;
    private final Paint pen = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Path path = new Path();
    private boolean greek, symbols, shift, controller, touchOnly;
    private static final int LEFT = 42, RIGHT = 44;
    private boolean previous, next;
    // Reuse existing controls, including their accessibility and hold actions.
    private static final int[] PAD = {
        0, 1, 2, DELETE,
        3, 4, 5, LEFT,
        6, 7, 8, RIGHT,
        45, 9, 46, ENTER
    };
    private static final int FIRST_MARK = 10;
    private String marks;
    // A tall separator is one key. Remember which half the D-pad entered
    // so that leaving it horizontally returns to the same row.
    private int markRowOffset;
    private String command = "Enter";
    private int selected, armed = -1, device;
    private long downTime;
    private float unit, top, left, rowHeight;

    KeyDeck(Context context, int color, boolean dark, int theme, Consumer<String> send) {
        super(context);
        this.send = send;
        // User choices are Auto, Pearl, Graphite and High contrast, in that order.
        highContrast = theme == 3;
        switch (theme) {
            case 1: dark = false; color = 0xff00685f; break;
            case 2: dark = true; color = 0xff7ff1df; break;
            case 3: dark = true; color = 0xffffea38; break;
        }
        paper = highContrast ? Color.BLACK : dark ? 0xff112435 : 0xffe4f5f4;
        face = highContrast ? 0xff0d0d0d : dark ? 0xff233f52 : 0xfffcffff;
        edge = highContrast ? Color.WHITE : dark ? 0xff091524 : 0xff9dbabe;
        ink = highContrast ? Color.WHITE : dark ? 0xfff1faff : 0xff143343;
        int tone = color | 0xff000000;
        for (int i = 0; i < 12 && contrast(tone, paper) < 4.5; i++)
            tone = blend(tone, ink, .20f);
        accent = tone;
        onAccent = contrast(accent, Color.WHITE) >= 4.5 ? Color.WHITE : Color.BLACK;
        tint = highContrast ? 0xff1a1a1a : blend(face, accent, .15f);
        pen.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
        pen.setTextAlign(Paint.Align.CENTER);
        setWillNotDraw(false);
        setBackgroundColor(paper);
        setSaveEnabled(false);
        setSaveFromParentEnabled(false);
        setImportantForAutofill(IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS);
        if (Build.VERSION.SDK_INT >= 30) setImportantForContentCapture(IMPORTANT_FOR_CONTENT_CAPTURE_NO_EXCLUDE_DESCENDANTS);
        for (int i = 0; i < keys.length; i++) addView(keys[i] = new Cap(context, i));
        reset(false);
    }

    private static int blend(int a, int b, float t) {
        return Color.rgb(Math.round(Color.red(a)*(1-t)+Color.red(b)*t),
                Math.round(Color.green(a)*(1-t)+Color.green(b)*t),
                Math.round(Color.blue(a)*(1-t)+Color.blue(b)*t));
    }

    private static double contrast(int a, int b) {
        float x = Color.luminance(a), y = Color.luminance(b);
        return (Math.max(x,y)+.05)/(Math.min(x,y)+.05);
    }

    void touchOnly() {
        touchOnly = true;
        refresh();
    }

    void reset(boolean numeric) { reset(numeric ? "" : null); }

    void reset(String numberMarks) {
        release();
        cancelPendingInputEvents();
        greek = shift = controller = symbols = false;
        marks = numberMarks;
        selected = marks == null ? 10 : 0;
        for (Cap key : keys)
            key.setVisibility(marks == null || padSlot(key.index) >= 0 ? VISIBLE : GONE);
        editor("Enter", false, false);
        requestLayout();
    }

    private int padSlot(int key) {
        for (int i = 0; i < PAD.length; i++)
            if (PAD[i] == key) return i;
        int mark = key - FIRST_MARK;
        return mark >= 0 && mark < marks.length() ? PAD.length + mark : -1;
    }

    // For signed or decimal input each of the two separators spans a pair of rows.
    private int movePad(int key, int code) {
        int slot = padSlot(key);
        int count = marks.length();
        int step = code == KEYCODE_DPAD_LEFT || code == KEYCODE_DPAD_UP ? -1 : 1;
        boolean horizontal = code == KEYCODE_DPAD_LEFT || code == KEYCODE_DPAD_RIGHT;
        if (slot >= PAD.length) {
            int mark = slot - PAD.length;
            if (!horizontal) return FIRST_MARK + (mark + count + step) % count;
            int row = mark * 4 / count + markRowOffset;
            return PAD[4 * row + (step > 0 ? 0 : 3)];
        }
        if (!horizontal) return PAD[(slot + 16 + 4 * step) % 16];
        int row = slot / 4;
        int next = slot % 4 + step;
        if (count > 0 && (next < 0 || next >= 4)) {
            int mark = row * count / 4;
            markRowOffset = row - mark * 4 / count;
            return FIRST_MARK + mark;
        }
        return PAD[4 * row + (next + 4) % 4];
    }

    void editor(String label, boolean backward, boolean forward) {
        release();
        markRowOffset = 0;
        command = label;
        previous = backward;
        next = forward;
        keys[LEFT].setOnLongClickListener(backward ? v -> jump("@previous") : null);
        keys[RIGHT].setOnLongClickListener(forward ? v -> jump("@next") : null);
        keys[LEFT].setLongClickable(backward);
        keys[RIGHT].setLongClickable(forward);
        refresh();
    }

    private boolean jump(String key) {
        release();
        press(key);
        return true;
    }

    private String token(int index) {
        if (marks != null && index >= FIRST_MARK && index < FIRST_MARK + marks.length())
            return String.valueOf(marks.charAt(index - FIRST_MARK));
        if (touchOnly && index == 45) return ",";
        if (index >= 40) return TOOLS[index-40];
        if (index == DELETE) return "@delete";
        if (index == SHIFT) return "@shift";
        if (index == ENTER) return "@enter";
        int page = symbols ? (shift ? 3 : 2) : (greek ? 1 : 0);
        int column = index % 10 - (index > SHIFT ? 1 : 0);
        char letter = PAGES[page][index/10].charAt(column);
        return String.valueOf(shift && !symbols ? Character.toUpperCase(letter) : letter);
    }

    private String legend(String key) {
        switch (key) {
            case "@language": return greek ? "EN" : "ΕΛ";
            case "@symbols": return symbols ? (greek ? "ΑΒΓ" : "ABC") : "#+=";
            case "@shift": return symbols ? (shift ? "1/2" : "2/2") : "⇧";
            case "@delete": return "⌫";
            case "@enter":
                switch (command) {
                    case "Enter": case "New line": return "↵";
                    case "Previous": return "Prev";
                    case "Action": return "→";
                    default: return command;
                }
            case "@left": return "‹";
            case "@right": return "›";
            case " ": return greek ? "Κενό" : "Space";
            default: return key;
        }
    }

    private String description(String key) {
        switch (key) {
            case "@delete": return "Delete";
            case "@enter": return touchOnly ? command : command + ", Start";
            case "@switch": return "Switch keyboard";
            case "@hide": return "Hide keyboard";
            case "@left": return previous ? "Cursor left. Hold or press L3 for previous field" : "Cursor left";
            case "@right": return next ? "Cursor right. Hold or press R3 for next field" : "Cursor right";
            case "@language": return greek ? "English" : "Ελληνικά";
            case "@symbols": return symbols ? "Letters" : "Symbols";
            case "@shift": return symbols ? "Next symbols" : "Shift";
            default: return legend(key);
        }
    }

    private void refresh() {
        for (Cap key : keys) {
            if (key.getVisibility() == GONE) continue;
            key.setContentDescription(description(token(key.index)));
            key.invalidate();
        }
        invalidate();
    }

    private boolean active() { return isAttachedToWindow() && isShown(); }

    private void press(String key) {
        if (!active()) return;
        switch (key) {
            case "@shift": shift = !shift; break;
            case "@symbols": symbols = !symbols; shift = false; break;
            case "@language": greek = !greek; symbols = shift = false; break;
            default:
                if (shift && !symbols && key.length() == 1 && Character.isLetter(key.charAt(0))) {
                    shift = false;
                    refresh();
                }
                send.accept(key);
                return;
        }
        refresh();
    }

    private void select(int next, boolean pad) {
        keys[selected].invalidate();
        // Touch and accessibility clicks select a key directly.
        if (!pad) markRowOffset = 0;
        controller = pad;
        selected = next;
        keys[selected].invalidate();
    }

    private static int move(int id, int code) {
        int row = id/10, col = id%10;
        if (code == KEYCODE_DPAD_LEFT || code == KEYCODE_DPAD_RIGHT) {
            int n = row == 4 ? TOOLS.length : 10;
            return row*10 + (col + (code == KEYCODE_DPAD_LEFT ? n-1 : 1))%n;
        }
        float x = row == 4 ? (EDGES[col]+EDGES[col+1])/2 : col+.5f;
        row = (row + (code == KEYCODE_DPAD_UP ? 4 : 1))%5;
        if (row != 4) return row*10+(int)x;
        int i = 0;
        while (x >= EDGES[i+1]) i++;
        return 40+i;
    }

    private int shortcut(int code, int current) {
        switch (code) {
            case KEYCODE_DPAD_CENTER:
            case KEYCODE_BUTTON_A: return current;
            case KEYCODE_BUTTON_B: return 46;
            case KEYCODE_BUTTON_X: return DELETE;
            case KEYCODE_BUTTON_Y: return 43;
            case KEYCODE_BUTTON_L1: return LEFT;
            case KEYCODE_BUTTON_R1: return RIGHT;
            case KEYCODE_BUTTON_THUMBL: return previous ? LEFT : -1;
            case KEYCODE_BUTTON_THUMBR: return next ? RIGHT : -1;
            case KEYCODE_BUTTON_L2:
            case KEYCODE_BUTTON_R2: return SHIFT;
            case KEYCODE_BUTTON_SELECT: return 40;
            case KEYCODE_BUTTON_START: return ENTER;
            default: return -1;
        }
    }

    // Hardware text, system keys and volume are left to their normal owners.
    boolean handle(KeyEvent event) {
        if (touchOnly || !active()) return false;
        int code = event.getKeyCode();
        if (code == KEYCODE_DPAD_UP || code == KEYCODE_DPAD_DOWN ||
                code == KEYCODE_DPAD_LEFT || code == KEYCODE_DPAD_RIGHT) {
            if (event.getAction() == ACTION_DOWN && !event.isCanceled()) {
                release();
                select(marks == null ? move(selected, code) : movePad(selected, code), true);
            }
            return true;
        }
        int target = shortcut(code, selected);
        if (target < 0) return false;
        // Do not send hidden space, shift or symbol shortcuts into number fields.
        if (keys[target].getVisibility() == GONE) return true;
        if (event.getAction() == ACTION_DOWN && event.getRepeatCount() == 0) {
            release();
            if (event.isCanceled()) return true;
            select(selected, true);
            armed = code;
            device = event.getDeviceId();
            downTime = event.getDownTime();
            keys[target].setPressed(true);
        }
        boolean same = armed == code && device == event.getDeviceId() && downTime == event.getDownTime();
        boolean field = code == KEYCODE_BUTTON_THUMBL || code == KEYCODE_BUTTON_THUMBR;
        boolean repeatable = !field && (target == DELETE || target == LEFT || target == RIGHT);
        if (event.getAction() == ACTION_UP || event.isCanceled()) {
            release();
            if (same && !repeatable && !event.isCanceled()) {
                if (field) jump(target == LEFT ? "@previous" : "@next");
                else press(token(target));
            }
        } else if (same && repeatable && event.getAction() == ACTION_DOWN) {
            press(token(target));
        }
        return true;
    }

    private final Runnable erase = new Runnable() {
        @Override public void run() {
            if (active() && keys[DELETE].isPressed() && armed < 0) {
                postDelayed(this, 75);
                press("@delete");
            }
        }
    };

    private void release() {
        removeCallbacks(erase);
        if (armed >= 0) keys[shortcut(armed, selected)].setPressed(false);
        armed = -1;
    }

    @Override protected void onDetachedFromWindow() {
        release();
        super.onDetachedFromWindow();
    }

    // On a second display fill the supplied stage. A normal IME reserves room for its editor.
    @Override protected void onMeasure(int widthSpec, int heightSpec) {
        DisplayMetrics dm = getResources().getDisplayMetrics();
        int w = resolveSize(dm.widthPixels, widthSpec);
        int desired = Math.round(Math.min(dm.heightPixels*.56f, 284*dm.density));
        int h = resolveSize(desired, heightSpec);
        setMeasuredDimension(w,h);
        int rows = marks == null ? 5 : 4;
        int columns = marks == null ? 10 : marks.isEmpty() ? 4 : 5;
        unit = Math.min(w*.976f/columns, h*(marks == null ? .39f : .47f));
        rowHeight = Math.min(h*.94f/rows, unit*1.24f);
        left = (w-columns*unit)/2;
        top = (h-rows*rowHeight)/2;
        for (Cap key : keys) {
            if (key.getVisibility() == GONE) continue;
            int i = key.index;
            int width = edgeX(i,1)-edgeX(i,0);
            int height = edgeY(i,1)-edgeY(i,0);
            key.measure(MeasureSpec.makeMeasureSpec(width,MeasureSpec.EXACTLY),
                    MeasureSpec.makeMeasureSpec(height,MeasureSpec.EXACTLY));
        }
    }

    private int edgeX(int index, int end) {
        if (marks != null) {
            int slot = padSlot(index);
            int col = slot >= PAD.length ? 0 : slot % 4 + (marks.isEmpty() ? 0 : 1);
            return Math.round(left + unit * (col + end));
        }
        int col = index%10+end;
        return Math.round(left+unit*(index>=40 ? EDGES[col] : col));
    }

    private int edgeY(int index, int end) {
        if (marks == null) return Math.round(top + rowHeight * (index/10 + end));
        int slot = padSlot(index);
        int boundary = slot < PAD.length ? slot / 4 + end : (slot - PAD.length + end) * 4 / marks.length();
        return Math.round(top + rowHeight * boundary);
    }

    @Override protected void onLayout(boolean changed, int l, int t, int r, int b) {
        for (Cap k : keys) {
            if (k.getVisibility() == GONE) continue;
            int i = k.index;
            k.layout(edgeX(i,0),edgeY(i,0),edgeX(i,1),edgeY(i,1));
        }
    }

    private void text(Canvas c, String label, float x, float y, float size, float width, int color) {
        pen.setColor(color);
        pen.setTextSize(size);
        float measured = pen.measureText(label);
        if (measured > width) pen.setTextSize(size*width/measured);
        c.drawText(label, x, y-(pen.ascent()+pen.descent())/2, pen);
    }

    private void hint(Canvas c, int column, String letter, String label) {
        float x = left + (.57f + 2.07f*column)*unit;
        float y = getHeight()-top/2;
        pen.setColor(accent);
        c.drawCircle(x,y,unit*.275f,pen);
        text(c,letter,x,y,unit*.34f,unit*.37f,onAccent);
        text(c,label,x+unit,y,unit*.355f,unit*1.25f,ink);
    }

    @Override protected void onDraw(Canvas c) {
        if (touchOnly || marks != null || top < unit*.78f || unit<=0) return;
        float cx = getWidth()/2f, cy = top/2;
        pen.setColor(accent);
        for (int row = -1; row<=0; row++) {
            float x = cx-unit*1.26f, y = cy+row*unit*.32f;
            c.drawRoundRect(x,y,x+unit*.44f,y+unit*.28f,unit*.06f,unit*.06f,pen);
        }
        text(c,greek ? "Ελληνικά" : "English",cx+unit*.34f,cy,unit*.44f,unit*1.98f,ink);
        if (previous) text(c,"L3  Prev",left+unit*1.32f,cy,unit*.34f,unit*2.1f,accent);
        if (next) text(c,"R3  Next",left+unit*8.68f,cy,unit*.34f,unit*2.1f,accent);
        hint(c,0,"A","Select");
        hint(c,1,"X","Delete");
        hint(c,2,"Y","Space");
        hint(c,3,"B","Hide");
        float center = getHeight()-top/2;
        text(c,"Start",left+unit*9.25f,center-unit*.14f,unit*.24f,unit*1.25f,accent);
        text(c,command,left+unit*9.25f,center+unit*.14f,unit*.27f,unit*1.28f,ink);
    }

    private void keyboardIcon(Canvas c, float x, float y, float size, boolean hide, int color, int fill) {
        c.save();
        c.translate(x,y);
        c.scale(size/24,size/24);
        pen.setColor(color);
        if (hide) {
            c.drawRoundRect(-11,-9,11,5,2,2,pen);
            path.reset();
            path.moveTo(-5,7); path.lineTo(5,7); path.lineTo(0,12); path.close();
            c.drawPath(path,pen);
            pen.setColor(fill);
            for (int i=-7; i<=7; i+=7) c.drawCircle(i,-5,1.4f,pen);
            c.drawRoundRect(-7,-1,7,1,1,1,pen);
        } else {
            for (int d = -1; d<=1; d+=2) {
                path.reset();
                path.moveTo(-9*d,-6*d); path.lineTo(4*d,-6*d);
                path.lineTo(4*d,-10*d); path.lineTo(11*d,-4.5f*d);
                path.lineTo(4*d,d); path.lineTo(4*d,-3*d);
                path.lineTo(-9*d,-3*d); path.close();
                c.drawPath(path,pen);
            }
        }
        c.restore();
    }

    private final class Cap extends View {
        final int index;
        Cap(Context context, int id) {
            super(context);
            index = id;
            setSoundEffectsEnabled(false);
            setHapticFeedbackEnabled(false);
            setOnClickListener(v -> {
                release();
                if (getVisibility() != VISIBLE) return;
                select(index, false);
                press(token(index));
            });
            if (id == DELETE) setOnLongClickListener(v -> { erase.run(); return true; });
        }

        @Override public CharSequence getAccessibilityClassName() { return "android.widget.Button"; }

        @Override public void setPressed(boolean pressed) {
            super.setPressed(pressed);
            invalidate();
        }

        @Override public boolean onTouchEvent(MotionEvent event) {
            if (event.getActionMasked()==MotionEvent.ACTION_DOWN) release();
            if (event.getActionMasked()==MotionEvent.ACTION_UP || event.getActionMasked()==MotionEvent.ACTION_CANCEL)
                removeCallbacks(erase);
            return super.onTouchEvent(event);
        }

        @Override protected void onDraw(Canvas c) {
            float w = getWidth(), h = getHeight(), size = Math.min(w,h);
            if (marks != null) size = Math.min(size, rowHeight);
            if (size<=0) return;
            float gap = size*.054f, lift = isPressed() ? 0 : size*.068f, radius = size*.21f;
            boolean chosen = controller && selected==index;
            boolean active = chosen || isPressed();
            boolean special = index==ENTER || index==DELETE || index==SHIFT || index>=40 ||
                    (marks != null && index >= FIRST_MARK);
            int fill = active ? accent : (special ? tint : face);
            int color = active ? onAccent : ink;
            pen.setColor(chosen ? accent : edge);
            c.drawRoundRect(gap,gap+size*.05f,w-gap,h-gap,radius,radius,pen);
            pen.setColor(fill);
            float line = highContrast ? size*.045f : 0;
            float inset = highContrast ? line : -lift*.6f;
            c.drawRoundRect(gap+line,gap+size*.05f+inset,
                    w-gap-line,h-gap-lift-line,radius,radius,pen);
            if (index==SHIFT && shift) {
                pen.setColor(active ? onAccent : accent);
                c.drawCircle(w*.8f,h*.22f,size*.052f,pen);
            }
            float y = (h-lift)/2;
            String key = token(index);
            if (key.equals("@switch") || key.equals("@hide"))
                keyboardIcon(c,w/2,y,size*.62f,key.equals("@hide"),color,fill);
            else if (index == ENTER && command.equals("Search")) {
                float x = w/2-size*.055f, cy = y-size*.055f;
                pen.setColor(color);
                c.drawCircle(x,cy,size*.205f,pen);
                pen.setStrokeWidth(size*.07f);
                c.drawLine(x,cy,x+size*.29f,cy+size*.29f,pen);
                pen.setColor(fill);
                c.drawCircle(x,cy,size*.135f,pen);
            } else {
                String label = legend(key);
                text(c,label,w/2,y,size*(index==DELETE ? .42f : label.length()==1 ? .53f : .39f),w-4*gap,color);
            }
        }
    }
}

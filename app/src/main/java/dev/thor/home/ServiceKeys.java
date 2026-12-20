package dev.thor.home;

import android.app.Activity;
import android.app.Dialog;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Insets;
import android.graphics.Paint;
import android.graphics.PorterDuff;
import android.graphics.drawable.GradientDrawable;
import android.os.Build;
import android.text.Editable;
import android.text.InputFilter;
import android.text.TextWatcher;
import android.text.InputType;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.View;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodManager;
import android.widget.Button;
import android.widget.EditText;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

import static android.view.ViewGroup.LayoutParams.MATCH_PARENT;
import static android.view.ViewGroup.LayoutParams.WRAP_CONTENT;

/** A native, session-only editor. No data binding, persistence or WebView. */
final class ServiceKeys extends Dialog {
    interface Apply { void accept(String artwork, String user, String achievements); }

    enum Goal {
        SESSION("Service keys", "Apply", "Optional keys for covers and player records."),
        SCRAPE("Artwork sources", "Search", "Leave both cards blank to search Steam only."),
        COVERS("Cover search", "Find covers", "Enter your SteamGridDB key to look up this game."),
        PROFILE("Player records", "Load profile", "Enter both fields to open your RetroAchievements dashboard.");

        final String title, action, guide;
        Goal(String title, String action, String guide) {
            this.title = title;
            this.action = action;
            this.guide = guide;
        }
    }

    private final Goal goal;
    private final java.util.Map<EditText, TextView> errors = new java.util.HashMap<>();
    private final int paper, ink, hint, accent, tint;
    private final EditText grid, user, api;
    private final Button back, apply;
    private View armed;
    private int armedCode, armedDevice;
    private long armedDownTime;

    ServiceKeys(Activity host, Goal goal, String color, boolean dark, String gridKey, String name,
                String webKey, Apply accept) {
        super(host, dark ? android.R.style.Theme_Material_NoActionBar :
                android.R.style.Theme_Material_Light_NoActionBar);
        this.goal = goal;
        setOwnerActivity(host);
        setCanceledOnTouchOutside(false);
        Window window = getWindow();
        window.addFlags(WindowManager.LayoutParams.FLAG_SECURE);
        window.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE |
                WindowManager.LayoutParams.SOFT_INPUT_STATE_HIDDEN);
        paper = dark ? 0xff172938 : 0xfffcfffe;
        ink = dark ? 0xfff0fbff : 0xff15343e;
        hint = dark ? 0xffbacfd9 : 0xff49646c;
        int source = color != null && color.matches("#[a-fA-F0-9]{6}") ?
                Color.parseColor(color) : 0xff118977;
        // Blend toward the text color until both the ring and the button label
        // contrast with the surface, even for a custom white or black accent.
        int tone = source;
        while (contrast(tone, paper) < 4.5) tone = mix(tone, ink, .18f);
        accent = tone;
        tint = mix(paper, source, dark ? .21f : .12f);

        ScrollView scroll = new ScrollView(getContext());
        scroll.setFillViewport(true);
        scroll.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS);
        if (Build.VERSION.SDK_INT >= 30) scroll.setImportantForContentCapture(View.IMPORTANT_FOR_CONTENT_CAPTURE_NO_EXCLUDE_DESCENDANTS);
        scroll.setSaveFromParentEnabled(false);
        scroll.setBackground(new GradientDrawable(GradientDrawable.Orientation.TL_BR,
                new int[]{tint, paper, mix(paper, source, .18f)}));
        if (Build.VERSION.SDK_INT >= 30) {
            window.setDecorFitsSystemWindows(false);
            scroll.setOnApplyWindowInsetsListener((v, insets) -> {
                Insets safe = insets.getInsets(WindowInsets.Type.systemBars() |
                        WindowInsets.Type.displayCutout() | WindowInsets.Type.ime());
                v.setPadding(safe.left, safe.top, safe.right, safe.bottom);
                return insets;
            });
        }
        LinearLayout content = stack(false);
        content.setGravity(Gravity.CENTER_VERTICAL);
        scroll.addView(content, MATCH_PARENT, WRAP_CONTENT);
        LinearLayout header = stack(true);
        // Use the same high-contrast pair as Apply on the launcher icon.
        ImageView emblem = new ImageView(getContext());
        emblem.setImageResource(host.getApplicationInfo().icon);
        emblem.setBackground(plate(accent, accent, 11, 0));
        emblem.setColorFilter(paper, PorterDuff.Mode.SRC_IN);
        emblem.setPadding(dp(6), dp(6), dp(6), dp(6));
        emblem.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        header.addView(emblem, dp(40), dp(40));
        TextView title = label(goal.title, 24, ink);
        title.setAccessibilityHeading(true);
        title.setPadding(dp(12), 0, 0, 0);
        header.addView(title, weighted());
        content.addView(header);
        TextView note = label(goal.guide + " Keys clear on profile switch or exit.", 14, hint);
        note.setPadding(0, dp(6), 0, dp(14));
        content.addView(note);

        LinearLayout cards = stack(true);
        LinearLayout art = card("SteamGridDB", 1);
        LinearLayout records = card("RetroAchievements", 2);
        grid = field(art, "API key", "Artwork key", gridKey, true);
        user = field(records, "Username", "Player name", name, false);
        api = field(records, "Web API key", "Personal key", webKey, true);
        EditText last = goal == Goal.COVERS ? grid : api;
        last.setImeOptions((last.getImeOptions() & ~EditorInfo.IME_MASK_ACTION) | EditorInfo.IME_ACTION_DONE);
        // Single-service requests keep the other session values untouched.
        boolean both = goal == Goal.SESSION || goal == Goal.SCRAPE;
        if (goal != Goal.PROFILE) cards.addView(art, both ? WRAP_CONTENT : MATCH_PARENT, WRAP_CONTENT);
        if (goal != Goal.COVERS) cards.addView(records, both ? WRAP_CONTENT : MATCH_PARENT, WRAP_CONTENT);
        content.addView(cards);

        LinearLayout buttons = stack(true);
        buttons.setPadding(0, dp(14), 0, 0);
        back = button("B   Back", false);
        back.setOnClickListener(v -> cancel());
        apply = button("A   " + goal.action, true);
        apply.setOnClickListener(v -> submit(accept));
        buttons.addView(back, weighted());
        LinearLayout.LayoutParams right = weighted();
        right.leftMargin = dp(12);
        buttons.addView(apply, right);
        content.addView(buttons);

        // Reflow in place on display and keyboard changes. Retain the cursor,
        // input connection and the user's typed values throughout.
        scroll.addOnLayoutChangeListener((v,l,t,r,b,ol,ot,or,ob) -> {
            int width = r-l-v.getPaddingLeft()-v.getPaddingRight();
            int side = Math.max(dp(14), (width-dp(both ? 790 : 520))/2);
            if (content.getPaddingLeft() != side) content.setPadding(side,dp(14),side,dp(14));
            if (!both) return;
            boolean wide = width >= dp(580 * Math.max(1, getContext().getResources().getConfiguration().fontScale));
            int orientation = wide ? LinearLayout.HORIZONTAL : LinearLayout.VERTICAL;
            if (cards.getOrientation() != orientation || art.getLayoutParams().width == WRAP_CONTENT) {
                cards.setOrientation(orientation);
                art.setLayoutParams(cardSize(wide));
                LinearLayout.LayoutParams second = cardSize(wide);
                if (wide) second.leftMargin = dp(12); else second.topMargin = dp(12);
                records.setLayoutParams(second);
            }
        });
        setContentView(scroll);
        window.setLayout(MATCH_PARENT, MATCH_PARENT);
    }

    private int dp(float n) { return Math.round(n * getContext().getResources().getDisplayMetrics().density); }
    private static int mix(int a, int b, float t) {
        return Color.rgb(Math.round(Color.red(a)*(1-t)+Color.red(b)*t),
                Math.round(Color.green(a)*(1-t)+Color.green(b)*t),
                Math.round(Color.blue(a)*(1-t)+Color.blue(b)*t));
    }
    private static double contrast(int a, int b) {
        double x = Color.luminance(a), y = Color.luminance(b);
        return (Math.max(x,y)+.05)/(Math.min(x,y)+.05);
    }

    private LinearLayout.LayoutParams weighted() {
        return new LinearLayout.LayoutParams(0, WRAP_CONTENT, 1);
    }
    private LinearLayout.LayoutParams cardSize(boolean wide) {
        return wide ? new LinearLayout.LayoutParams(0, MATCH_PARENT, 1) :
                new LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT);
    }
    private LinearLayout stack(boolean row) {
        LinearLayout group = new LinearLayout(getContext());
        group.setOrientation(row ? LinearLayout.HORIZONTAL : LinearLayout.VERTICAL);
        group.setGravity(Gravity.CENTER_VERTICAL);
        return group;
    }
    private GradientDrawable plate(int color, int border, int radius, int stroke) {
        GradientDrawable shape = new GradientDrawable();
        shape.setCornerRadius(dp(radius));
        shape.setColor(color);
        shape.setStroke(dp(stroke), border);
        return shape;
    }
    private TextView label(String text, int size, int color) {
        TextView label = new TextView(getContext());
        label.setText(text);
        label.setTextColor(color);
        label.setTextSize(size);
        label.setTypeface(NativeType.round(getContext()));
        return label;
    }
    private LinearLayout card(String name, int symbol) {
        LinearLayout card = stack(false), header = stack(true);
        card.setBackground(plate(paper, mix(paper, accent, .24f), 20, 1));
        card.setPadding(dp(16), dp(14), dp(16), dp(14));
        header.addView(new Mark(symbol), dp(32), dp(32));
        TextView title = label(name, 18, ink);
        title.setAccessibilityHeading(true);
        title.setPadding(dp(9), 0, 0, 0);
        header.addView(title, weighted());
        card.addView(header);
        return card;
    }
    private EditText field(LinearLayout card, String name, String hintText, String value, boolean secret) {
        TextView caption = label(name, 13, hint);
        caption.setPadding(0, dp(10), 0, dp(3));
        card.addView(caption);
        EditText edit = new EditText(getContext());
        edit.setId(View.generateViewId());
        caption.setLabelFor(edit.getId());
        edit.setSaveEnabled(false);
        edit.setSaveFromParentEnabled(false);
        edit.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
        if (Build.VERSION.SDK_INT >= 30) edit.setImportantForContentCapture(View.IMPORTANT_FOR_CONTENT_CAPTURE_NO);
        edit.setSingleLine();
        edit.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS |
                (secret ? InputType.TYPE_TEXT_VARIATION_PASSWORD : InputType.TYPE_TEXT_VARIATION_NORMAL));
        edit.setImeOptions(EditorInfo.IME_ACTION_NEXT | EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING |
                EditorInfo.IME_FLAG_NO_EXTRACT_UI | EditorInfo.IME_FLAG_NO_FULLSCREEN);
        // Preserve one overflow character so a long paste cannot silently
        // submit the first 160 characters as an apparently valid credential.
        edit.setFilters(new InputFilter[]{new InputFilter.LengthFilter(161)});
        edit.setHint(hintText);
        edit.setHintTextColor(hint);
        edit.setTextColor(ink);
        edit.setTypeface(NativeType.round(getContext()));
        edit.setTextSize(16);
        edit.setText(value);
        edit.setSelection(edit.length());
        edit.setOnEditorActionListener((v,action,event) -> {
            if (action != EditorInfo.IME_ACTION_NEXT && action != EditorInfo.IME_ACTION_DONE) return false;
            if (v == api || goal == Goal.COVERS) {
                keyboard(false);
                apply.requestFocusFromTouch();
            } else (v == grid ? user : api).requestFocusFromTouch();
            return true;
        });
        styleControl(edit, false);
        TextView error = label("", 14, accent);
        error.setVisibility(View.GONE);
        error.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
        error.setPadding(0, 0, 0, dp(4));
        errors.put(edit, error);
        card.addView(error, MATCH_PARENT, WRAP_CONTENT);
        card.addView(edit, MATCH_PARENT, WRAP_CONTENT);
        edit.addTextChangedListener(new TextWatcher() {
            public void beforeTextChanged(CharSequence s, int start, int count, int after) {}
            public void onTextChanged(CharSequence s, int start, int before, int count) {}
            public void afterTextChanged(Editable text) { error.setVisibility(View.GONE); }
        });
        return edit;
    }
    private void submit(Apply accept) {
        if (!isShowing()) return;
        String artwork = grid.getText().toString().trim();
        String player = user.getText().toString().trim();
        String achievements = api.getText().toString().trim();
        if (goal != Goal.PROFILE && !valid(grid, artwork,
                goal == Goal.COVERS ? "Enter your SteamGridDB key." : "")) return;
        if (goal != Goal.COVERS) {
            boolean pair = goal == Goal.PROFILE || !player.isEmpty() || !achievements.isEmpty();
            if (!valid(user, player, pair ? "Enter your player name." : "")) return;
            if (!valid(api, achievements, pair ? "Enter your Web API key." : "")) return;
        }
        dismiss();
        accept.accept(artwork, player, achievements);
    }

    private boolean valid(EditText field, String value, String required) {
        if (field.length() > 160) return problem(field, "Use up to 160 characters.");
        if (value.isEmpty() && !required.isEmpty()) return problem(field, required);
        for (int i = 0; i < value.length(); i++) {
            char c = value.charAt(i);
            if (Character.isISOControl(c) || Character.getType(c) == Character.FORMAT)
                return problem(field, "Remove hidden characters.");
            if (field != user && (Character.isWhitespace(c) || Character.isSpaceChar(c)))
                return problem(field, "Remove spaces inside the key.");
        }
        return true;
    }

    private boolean problem(EditText field, String message) {
        TextView error = errors.get(field);
        error.setVisibility(View.VISIBLE);
        error.setText(message);
        field.requestFocusFromTouch();
        return false;
    }
    private Button button(String name, boolean filled) {
        Button button = new Button(getContext());
        button.setAllCaps(false);
        button.setText(name);
        button.setTypeface(NativeType.round(getContext()));
        button.setLetterSpacing(0f);
        button.setTextSize(16);
        button.setTextColor(filled ? paper : ink);
        styleControl(button, filled);
        return button;
    }
    private void styleControl(TextView view, boolean filled) {
        int fill = filled ? accent : tint;
        int line = mix(fill, ink, .25f);
        view.setBackground(plate(fill,line,14,1));
        view.setOnFocusChangeListener((v,focus) -> {
            if (!focus && armed == v) disarm();
            v.setBackground(plate(fill, focus ? (filled ? ink : accent) : line, 14, focus ? 3 : 1));
        });
        view.setMinHeight(dp(49));
        view.setPadding(dp(13), dp(8), dp(13), dp(8));
    }
    private void keyboard(boolean show) {
        InputMethodManager ime = getContext().getSystemService(InputMethodManager.class);
        View focused = getCurrentFocus();
        if (ime == null || focused == null) return;
        if (show) ime.showSoftInput(focused, 0);
        else ime.hideSoftInputFromWindow(focused.getWindowToken(), 0);
    }
    private View[] controls() {
        if (goal == Goal.COVERS) return new View[]{grid,apply,back};
        if (goal == Goal.PROFILE) return new View[]{user,api,apply,back};
        return new View[]{grid,user,api,apply,back};
    }
    private void disarm() {
        if (armed instanceof Button) armed.setPressed(false);
        armed = null;
    }

    @Override public void onWindowFocusChanged(boolean focused) {
        if (!focused) disarm();
        super.onWindowFocusChanged(focused);
    }

    @Override public boolean onKeyDown(int code, KeyEvent event) {
        if (code == KeyEvent.KEYCODE_BUTTON_B || code == KeyEvent.KEYCODE_ESCAPE) {
            if (event.getRepeatCount() == 0) cancel();
            return true;
        }
        return super.onKeyDown(code, event);
    }
    @Override public boolean dispatchKeyEvent(KeyEvent event) {
        int code = event.getKeyCode();
        View focus = getCurrentFocus();
        if (code == KeyEvent.KEYCODE_BUTTON_A || code == KeyEvent.KEYCODE_DPAD_CENTER) {
            // A release can arrive from another controller or after the IME
            // returns focus. Only a complete, uninterrupted press may submit.
            if (event.getAction() == KeyEvent.ACTION_DOWN && event.getRepeatCount() == 0) {
                disarm();
                if (event.isCanceled()) return true;
                if (!(focus instanceof Button) && !(focus instanceof EditText)) {
                    controls()[0].requestFocusFromTouch();
                    focus = getCurrentFocus();
                }
                armed = focus;
                armedCode = code;
                armedDevice = event.getDeviceId();
                armedDownTime = event.getDownTime();
                if (armed instanceof Button) armed.setPressed(true);
            } else if (event.getAction() == KeyEvent.ACTION_UP) {
                boolean valid = armed != null && armed == focus && !event.isCanceled()
                        && armedCode == code && armedDevice == event.getDeviceId()
                        && armedDownTime == event.getDownTime();
                disarm();
                if (valid && focus instanceof Button) focus.performClick();
                else if (valid && focus instanceof EditText) keyboard(true);
            }
            return true;
        }
        if (code == KeyEvent.KEYCODE_DPAD_UP || code == KeyEvent.KEYCODE_DPAD_DOWN) {
            if (event.getAction() == KeyEvent.ACTION_DOWN) {
                View[] order = controls();
                int index = java.util.Arrays.asList(order).indexOf(focus);
                int step = code == KeyEvent.KEYCODE_DPAD_DOWN ? 1 : -1;
                int next = Math.max(0,Math.min(order.length-1,index+step));
                order[next].requestFocusFromTouch();
                if (order[next] instanceof Button) keyboard(false);
            }
            return true;
        }
        return super.dispatchKeyEvent(event);
    }
    @Override protected void onStop() {
        disarm();
        grid.getText().clear();
        user.getText().clear();
        api.getText().clear();
        super.onStop();
    }

    /** Hand-drawn cover grid and achievement cup. */
    private final class Mark extends View {
        private final int symbol;
        private final Paint pen = new Paint(Paint.ANTI_ALIAS_FLAG);
        Mark(int symbol) {
            super(ServiceKeys.this.getContext());
            this.symbol = symbol;
            setBackground(plate(tint, tint, 11, 0));
            pen.setColor(accent);
            pen.setStrokeCap(Paint.Cap.ROUND);
            pen.setStrokeJoin(Paint.Join.ROUND);
            pen.setStyle(Paint.Style.STROKE);
            pen.setStrokeWidth(1.8f);
        }
        @Override protected void onDraw(Canvas canvas) {
            canvas.scale(getWidth()/32f, getHeight()/32f);
            if (symbol == 1) {
                for (int x : new int[]{7,17}) for (int y : new int[]{7,17})
                    canvas.drawRoundRect(x,y,x+8,y+8,1.8f,1.8f,pen);
            } else {
                canvas.drawRoundRect(10,7,22,19,5,5,pen);
                canvas.drawArc(5,8,17,17,90,110,false,pen);
                canvas.drawArc(15,8,27,17,0,100,false,pen);
                canvas.drawLine(16,19,16,24,pen);
                canvas.drawLine(11,25,21,25,pen);
            }
        }
    }
}

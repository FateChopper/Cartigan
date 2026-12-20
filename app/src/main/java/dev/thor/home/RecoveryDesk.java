package dev.thor.home;

import android.content.res.Configuration;
import android.graphics.*;
import static dev.thor.home.DeskGlyph.Shape;
import android.view.*;
import android.widget.*;
import java.util.ArrayList;
import java.util.List;

/** A native control surface over LaunchPanel. Nothing in it needs a working renderer. */
final class RecoveryDesk extends LinearLayout {
    private static final String[] IDS = {"keyboard","buttons","sleep","audio"};
    private static final String[] TITLES = {"Keyboard","Buttons & volume","Sleep & standby","Audio DSP"};
    private static final String[] NOTES = {"Input and typing","AYN and media","Lock and timer","Output presets"};
    private static final Shape[] MARKS = {Shape.KEYBOARD,Shape.BUTTONS,Shape.MOON,Shape.EQ};
    private DeskLayout layout;
    private final MainActivity host;
    private final RecoveryControls controls;
    private final Runnable exit;
    private final LinearLayout paper;
    private final TextView heading, message;
    private final ScrollView scroll;
    private final Button back;
    private final List<Button> keys = new ArrayList<>();
    private int page = -1, cursor;
    private boolean confirming;
    private View armed;
    private int pressed = -1;
    private boolean centered = true;

    RecoveryDesk(MainActivity activity, Runnable close) {
        super(activity);
        host = activity;
        controls = new RecoveryControls(host);
        exit = close;
        setOrientation(VERTICAL);
        setGravity(Gravity.CENTER_HORIZONTAL);
        setBackground(PocketStyle.background());
        setClickable(true);
        layout = metrics(getResources().getConfiguration());
        LinearLayout header = new LinearLayout(host);
        header.setGravity(Gravity.CENTER_VERTICAL);
        heading = text(23, PocketStyle.INK);
        heading.setAccessibilityHeading(true);
        heading.setTypeface(Typeface.DEFAULT_BOLD);
        header.addView(heading, new LayoutParams(0,-2,1));
        back = button("Back", this::back);
        back.setGravity(Gravity.CENTER);
        chrome();
        header.addView(back);
        addView(header, -1,-2);
        message = text(14, PocketStyle.MUTED);
        message.setAccessibilityLiveRegion(ACCESSIBILITY_LIVE_REGION_POLITE);
        message.setPadding(dp(2), dp(3), dp(2), dp(6));
        addView(message, -1,-2);
        scroll = new ScrollView(host);
        scroll.setFillViewport(true);
        scroll.setSaveEnabled(false);
        paper = new LinearLayout(host);
        paper.setOrientation(VERTICAL);
        paper.setGravity(Gravity.CENTER_VERTICAL);
        scroll.addView(paper,-1,-2);
        addView(scroll,new LayoutParams(-1,0,1));
        home(0);
    }

    private static DeskLayout metrics(Configuration config) {
        return new DeskLayout(config.screenWidthDp,config.screenHeightDp,config.fontScale);
    }

    private void chrome() {
        setPadding(dp(layout.gutter),dp(7),dp(layout.gutter),dp(8));
        heading.setTextSize(layout.roomy?26:20);
        heading.setCompoundDrawablePadding(dp(10));
        heading.setCompoundDrawablesRelative(layout.hints?new DeskGlyph(Shape.DEVICE,dp(34)):null,null,null,null);
        heading.setGravity(Gravity.CENTER_VERTICAL|Gravity.START);
        back.setBackground(PocketStyle.button(host));
        back.setMinWidth(dp(layout.hints?100:72));
        back.setCompoundDrawablePadding(dp(7));
        back.setCompoundDrawablesRelative(layout.hints?new DeskGlyph(Shape.BACK,dp(22)):null,null,null,null);
    }

    @Override protected void onConfigurationChanged(Configuration config) {
        super.onConfigurationChanged(config);
        int focused=keys.indexOf(findFocus());
        layout=metrics(config);
        chrome();
        // Rebuild focus with the new widths and drop an armed confirmation.
        if (page<0) home(Math.max(0,focused));
        else details(confirming||focused<0?cursor:focused,"");
    }

    private int dp(int n) {
        return Math.round(n * getResources().getDisplayMetrics().density);
    }

    private TextView text(int size,int color) {
        TextView t = new TextView(host);
        t.setTextSize(size);
        t.setTextColor(color);
        return t;
    }

    private Button button(String title, Runnable action) {
        Button b = new Button(host,null,0);
        b.setId(View.generateViewId());
        b.setAllCaps(false);
        b.setMinHeight(dp(52));
        b.setMinWidth(0);
        b.setTextSize(layout.title);
        b.setTypeface(Typeface.create("sans-serif-medium",0));
        b.setTextColor(PocketStyle.INK);
        b.setBackground(PocketStyle.tile(host));
        int inset=dp(layout.roomy?17:11);
        b.setPadding(inset,dp(8),inset,dp(10));
        b.setText(title);
        b.setFocusable(true);
        b.setOnClickListener(v -> {
            if (b.isAttachedToWindow() && host.hasWindowFocus() && !host.isFinishing()) action.run();
        });
        return b;
    }

    private Button choice(Shape symbol,String title,String hint,Runnable next) {
        Button b = button(title,next);
        b.setGravity(Gravity.CENTER_VERTICAL | Gravity.START);
        b.setMinHeight(dp(layout.itemHeight));
        b.setCompoundDrawablePadding(dp(layout.roomy?14:9));
        DeskGlyph mark=symbol!=null&&layout.markers?new DeskGlyph(symbol,dp(layout.icon)):null;
        DeskGlyph select=layout.hints?new DeskGlyph(Shape.SELECT,dp(24)):null;
        b.setCompoundDrawablesRelative(mark,null,select,null);
        if (!hint.isEmpty()) {
            android.text.SpannableString lines = new android.text.SpannableString(title+"\n"+hint);
            int start = title.length()+1;
            lines.setSpan(new android.text.style.RelativeSizeSpan(.82f),start,lines.length(),0);
            lines.setSpan(new android.text.style.ForegroundColorSpan(PocketStyle.MUTED),start,lines.length(),0);
            b.setText(lines);
        }
        keys.add(b);
        return b;
    }

    private void begin(String title, String status) {
        disarm();
        heading.setText(title);
        message.setText(status);
        message.setVisibility(status.isEmpty()?GONE:VISIBLE);
        confirming = false;
        keys.clear();
        paper.removeAllViews();
        scroll.scrollTo(0,0);
    }

    private LayoutParams gap(int width, float weight) {
        LayoutParams p = new LayoutParams(width,-2,weight);
        int inset=dp(layout.gap);
        p.setMargins(inset,inset,inset,inset);
        return p;
    }

    private void focus(int index) {
        if (keys.isEmpty()) return;
        Button key = keys.get(Math.min(index, keys.size()-1));
        key.requestFocusFromTouch();
        key.post(()->{
            if (key.isFocused() && key.isAttachedToWindow())
                key.requestRectangleOnScreen(new Rect(0,0,key.getWidth(),key.getHeight()),true);
        });
    }

    private void home(int start) {
        page = -1;
        begin("Console controls","");
        boolean compact = !layout.paired;
        LinearLayout line = null;
        for (int n=0;n<IDS.length;n++) {
            if (compact || n%2==0) {
                line = new LinearLayout(host);
                line.setBaselineAligned(false);
                paper.addView(line,-1,-2);
            }
            int slot=n;
            Button key=choice(MARKS[n],TITLES[n],NOTES[n],()->{page=slot; details(0,"");});
            key.setMinHeight(dp(layout.tileHeight));
            line.addView(key,gap(0,1));
        }
        paper.addView(choice(Shape.DEVICE,"Display report","Native Home and WebView",host::showDisplayReport),gap(-1,0));
        focus(start);
    }

    private void details(int selected,String status) {
        begin(TITLES[page],status);
        for (RecoveryControls.Row row : controls.rows(IDS[page])) {
            int index=keys.size();
            Button key=choice(DeskGlyph.forRow(row.id),row.label,row.detail,()->{
                cursor=index;
                if (row.confirm) confirm(row);
                else apply(row,false);
            });
            paper.addView(key,gap(-1,0));
        }
        cursor=Math.max(0,Math.min(selected,keys.size()-1));
        focus(cursor);
    }

    private void confirm(RecoveryControls.Row row) {
        begin(row.label,"");
        confirming=true;
        TextView note=text(17,PocketStyle.INK);
        note.setPadding(dp(12),dp(10),dp(12),dp(14));
        note.setText(row.prompt);
        paper.addView(note,-1,-2);
        paper.addView(choice(null,"Cancel","",this::back),gap(-1,0));
        String accept=row.id.equals("sleep.now")?"Lock now":"Continue";
        paper.addView(choice(null,accept,"",()->apply(row,true)),gap(-1,0));
        focus(0);
    }

    private void apply(RecoveryControls.Row row,boolean confirmed) {
        if (row.confirm!=confirmed || !host.hasWindowFocus()) return;
        String report=controls.act(row.id,confirmed);
        details(cursor,report==null?"":report);
    }

    void activate(){ focus(0); }
    void audioChanged(){ if(page==3)refresh(); }

    void refresh() {
        if (page<0 || confirming || !isShown() || !host.hasWindowFocus()) return;
        int index=keys.indexOf(findFocus());
        if(index>=0) details(index,"");
    }

    void back() {
        if (confirming) details(cursor,"");
        else if (page>=0) home(page);
        else exit.run();
    }

    void disarm() {
        if (armed!=null) armed.setPressed(false);
        armed=null;
        pressed=-1;
    }

    void suspend() {
        disarm();
        if (confirming) back();
    }

    @Override public boolean dispatchKeyEvent(KeyEvent event) {
        int code=event.getKeyCode();
        boolean goBack=code==KeyEvent.KEYCODE_BUTTON_B || code==KeyEvent.KEYCODE_BACK || code==KeyEvent.KEYCODE_ESCAPE;
        if (!goBack && code!=KeyEvent.KEYCODE_BUTTON_A && code!=KeyEvent.KEYCODE_ENTER &&
                code!=KeyEvent.KEYCODE_DPAD_CENTER) return super.dispatchKeyEvent(event);
        if (event.getAction()==KeyEvent.ACTION_DOWN && event.getRepeatCount()==0) {
            disarm();
            pressed=code;
            armed=goBack?back:findFocus();
            if (armed!=null) armed.setPressed(true);
        } else if (event.getAction()==KeyEvent.ACTION_UP && code==pressed) {
            View target=armed;
            disarm();
            if (target!=null && (goBack || target==findFocus()) && !event.isCanceled() &&
                    target.isAttachedToWindow() && host.hasWindowFocus()) target.performClick();
        }
        return true;
    }

    boolean stick(MotionEvent event) {
        if (event.getAction()!=MotionEvent.ACTION_MOVE || !event.isFromSource(InputDevice.SOURCE_CLASS_JOYSTICK))
            return false;
        float x=stronger(event,MotionEvent.AXIS_X,MotionEvent.AXIS_Z,MotionEvent.AXIS_HAT_X);
        float y=stronger(event,MotionEvent.AXIS_Y,MotionEvent.AXIS_RZ,MotionEvent.AXIS_HAT_Y);
        float strength=Math.max(Math.abs(x),Math.abs(y));
        if(strength<.34f) centered=true;
        if(!centered || strength<.64f) return true;
        centered=false;
        int direction=Math.abs(x)>Math.abs(y)?(x>0?FOCUS_RIGHT:FOCUS_LEFT):(y>0?FOCUS_DOWN:FOCUS_UP);
        View active=findFocus(), next=active==null?null:active.focusSearch(direction);
        if(next==back || keys.contains(next)) next.requestFocusFromTouch();
        else if(active==null) focus(0);
        return true;
    }

    private static float stronger(MotionEvent e,int a,int b,int c) {
        float x=e.getAxisValue(a),y=e.getAxisValue(b),z=e.getAxisValue(c);
        float main=Math.abs(x)>Math.abs(y)?x:y;
        return Math.abs(main)>Math.abs(z)?main:z;
    }
}

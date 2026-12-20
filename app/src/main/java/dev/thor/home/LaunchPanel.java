package dev.thor.home;

import android.app.Activity;
import android.graphics.Typeface;
import android.view.*;
import android.widget.*;

/** Always native, so it can stay interactive with no WebView provider. */
final class LaunchPanel extends FrameLayout {
    private final LinearLayout column, brand, rail;
    private final NativeBackdrop backdrop;
    private PanelSize size;
    private int lastWidth, lastHeight;
    private float lastFont, lastDensity;

    static final class PanelSize {
        final boolean wide, marks;
        final int width, keyHeight, logo;
        PanelSize(int w, int h, float font) {
            float scale = Math.max(1f, font);
            wide = w >= 650 * scale && w >= h * 1.28f;
            int available = Math.max(1, w - 28 - (wide ? 286 : 0));
            width = Math.min(available, Math.round(316 * scale));
            marks = width >= 276 * scale;
            keyHeight = h < 385 ? 48 : 56;
            logo = wide ? 100 : h < 440 ? 40 : 56;
        }
    }
    private final TextView detail;
    private final Button apps, library, controls, retry, home;
    private final ImageView icon;
    private int dp(int x){return Math.round(x*getResources().getDisplayMetrics().density);}
    LaunchPanel(Activity owner, View.OnKeyListener confirm){
        super(owner);
        PocketStyle.Pearl pearl = new PocketStyle.Pearl();
        setBackground(pearl);
        backdrop = new NativeBackdrop(this, pearl);
        setClickable(true);
        setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
        ScrollView scroll=new ScrollView(owner);
        scroll.setFillViewport(true);
        scroll.setOverScrollMode(OVER_SCROLL_IF_CONTENT_SCROLLS);
        column=new LinearLayout(owner);
        column.setOrientation(LinearLayout.VERTICAL);
        column.setGravity(Gravity.CENTER);
        column.setPadding(dp(14),dp(12),dp(14),dp(12));
        scroll.addView(column,-1,-2);
        addView(scroll,-1,-1);
        brand=new LinearLayout(owner);
        brand.setOrientation(LinearLayout.VERTICAL);
        brand.setGravity(Gravity.CENTER);
        rail=new LinearLayout(owner);
        rail.setOrientation(LinearLayout.VERTICAL);
        rail.setVisibility(GONE);
        column.addView(brand,-1,-2);
        column.addView(rail,-1,-2);
        icon=new ImageView(owner);
        icon.setImageResource(owner.getApplicationInfo().icon);
        icon.setScaleType(ImageView.ScaleType.FIT_CENTER);
        brand.addView(icon,dp(80),dp(80));
        TextView title=label(29, PocketStyle.INK);
        title.setText("Cartigan");
        title.setTypeface(Typeface.DEFAULT_BOLD);
        title.setLetterSpacing(-0.035f);
        title.setAccessibilityHeading(true);
        brand.addView(title,-2,-2);
        detail=label(15, PocketStyle.MUTED);
        detail.setPadding(dp(2),dp(2),dp(2),dp(10));
        detail.setAccessibilityLiveRegion(ACCESSIBILITY_LIVE_REGION_POLITE);
        detail.setText("Opening your library…");
        brand.addView(detail,-2,-2);
        apps=action("Open apps",confirm);
        library=action("Browse games",confirm);
        controls=action("Console controls",confirm);
        retry=action("Retry Cartigan",confirm);
        home=action("Android Home settings",confirm);
        android.content.res.Configuration config=getResources().getConfiguration();
        fit(dp(config.screenWidthDp), dp(config.screenHeightDp));
        apps.setNextFocusDownId(library.getId());
        library.setNextFocusUpId(apps.getId());
        retry.setNextFocusDownId(home.getId());
        controls.setNextFocusUpId(library.getId());
        library.setNextFocusDownId(controls.getId());
        retry.setNextFocusUpId(controls.getId());
    }
    @Override protected void onMeasure(int widthSpec, int heightSpec) {
        fit(MeasureSpec.getSize(widthSpec), MeasureSpec.getSize(heightSpec));
        super.onMeasure(widthSpec, heightSpec);
    }

    private void fit(int width, int height) {
        float density = getResources().getDisplayMetrics().density;
        float font = getResources().getConfiguration().fontScale;
        if(size != null && lastWidth == width && lastHeight == height &&
                lastDensity == density && lastFont == font) return;
        lastWidth=width;
        lastHeight=height;
        lastDensity=density;
        lastFont=font;
        size=new PanelSize((int)(width/density), (int)(height/density), font);
        column.setOrientation(size.wide ? LinearLayout.HORIZONTAL : LinearLayout.VERTICAL);
        column.setPadding(dp(14),dp(12),dp(14),dp(12));
        brand.getLayoutParams().width=size.wide ? dp(258) : -1;
        LinearLayout.LayoutParams item=(LinearLayout.LayoutParams)rail.getLayoutParams();
        item.width=dp(size.width);
        item.setMarginStart(size.wide ? dp(28) : 0);
        rail.setLayoutParams(item);
        int markSize=dp(rail.getVisibility()==GONE ? 80 : size.logo);
        icon.getLayoutParams().height=markSize;
        icon.getLayoutParams().width=markSize;
        icon.requestLayout();
        mark(apps,DeskGlyph.Shape.APPS);
        mark(library,DeskGlyph.Shape.CARTRIDGE);
        mark(controls,DeskGlyph.Shape.BUTTONS);
        mark(retry,DeskGlyph.Shape.DEVICE);
        mark(home,DeskGlyph.Shape.HOME);
    }

    private void mark(Button button, DeskGlyph.Shape glyph){
        button.setMinHeight(dp(size.keyHeight));
        button.setPadding(dp(15),dp(8),dp(15),dp(8));
        if(!size.marks){
            button.setCompoundDrawablesRelative(null,null,null,null);
            button.setGravity(Gravity.CENTER);
            return;
        }
        button.setCompoundDrawablesRelative(new DeskGlyph(glyph,dp(29)),null,
                new DeskGlyph(DeskGlyph.Shape.SELECT,dp(23)),null);
        button.setCompoundDrawablePadding(dp(12));
        button.setGravity(Gravity.START|Gravity.CENTER_VERTICAL);
    }
    private TextView label(int sp,int color){
        TextView v=new TextView(getContext());
        v.setTextSize(sp);
        v.setGravity(Gravity.CENTER);
        v.setTextColor(color);
        return v;
    }
    private Button action(String name, View.OnKeyListener confirm){
        Button b=new Button(getContext(),null,0);
        b.setId(View.generateViewId());
        b.setText(name);
        b.setAllCaps(false);
        b.setTextSize(16);
        b.setGravity(Gravity.CENTER);
        b.setTypeface(Typeface.DEFAULT_BOLD);
        b.setTextColor(PocketStyle.INK);
        b.setBackground(PocketStyle.button(getContext()));
        b.setFocusable(true);
        b.setClickable(true);
        b.setMinWidth(0);
        b.setOnKeyListener((v,key,event)->confirmKey(confirm,v,key,event));
        b.setOnFocusChangeListener((v,focused)->{if(!focused && ownerButton==v)cancelKey();});
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);
        lp.topMargin=dp(5);
        b.setVisibility(GONE);
        rail.addView(b,lp);
        return b;
    }
    @Override public void onWindowFocusChanged(boolean focus) {
        super.onWindowFocusChanged(focus);
        backdrop.focus(focus && nativeStartup);
    }

    // Console controls hides this view while the activity still owns focus.
    // The visibility callback also covers returning with the same window.
    @Override public void onVisibilityAggregated(boolean visible) {
        super.onVisibilityAggregated(visible);
        if (nativeStartup) backdrop.focus(visible && hasWindowFocus());
    }

    @Override protected void onDetachedFromWindow() {
        backdrop.focus(false);
        super.onDetachedFromWindow();
    }

    private boolean nativeStartup;
    void nativeHome(){
        nativeStartup=true;
        backdrop.enable();
        retry.setText("Open full library once");
    }

    void actions(boolean lost,Runnable open,Runnable games,Runnable setup,Runnable again,Runnable settings){
        rail.setVisibility(VISIBLE);
        icon.getLayoutParams().height=dp(size.logo);
        icon.getLayoutParams().width=dp(size.logo);
        icon.requestLayout();
        detail.setText(nativeStartup?"Native Home":
                lost?"Display paused. Open a game or try again.":"Still loading. Games and apps are available now.");
        apps.setOnClickListener(v->open.run());
        library.setOnClickListener(v->games.run());
        controls.setOnClickListener(v->setup.run());
        controls.setVisibility(VISIBLE);
        retry.setOnClickListener(v->again.run());
        home.setOnClickListener(v->settings.run());
        apps.setVisibility(VISIBLE);
        library.setVisibility(VISIBLE);
        retry.setVisibility(lost?VISIBLE:GONE);
        home.setVisibility(VISIBLE);
        controls.setNextFocusDownId(lost?retry.getId():home.getId());
        home.setNextFocusUpId(lost?retry.getId():controls.getId());
        apps.requestFocus();
    }
    void aynHint(boolean enabled){
        controls.setText(enabled ? "Console controls · AYN" : "Console controls");
    }
    boolean canUseAyn(){
        return nativeStartup && !touching && ownerButton==null && controls.isShown() &&
                !apps.isPressed() && !library.isPressed() && !controls.isPressed() &&
                !retry.isPressed() && !home.isPressed();
    }
    void notice(String text){detail.setText(text);}
    void focusControls(){controls.requestFocusFromTouch();}
    void focusLibrary(){library.requestFocus();}
    void focusAction(){
        if(touching)return;
        if(!apps.hasFocus()&&!library.hasFocus()&&!controls.hasFocus()&&!retry.hasFocus()&&!home.hasFocus())apps.requestFocusFromTouch();
    }
    // Match the actual press, not just a pressed drawable. A connected pad or
    // a touch can otherwise supply the release for a different controller.
    private View ownerButton;
    private int ownerDevice;
    private long ownerTime;
    private boolean centered=true,touching;
    private void cancelKey(){
        if(ownerButton!=null)ownerButton.setPressed(false);
        ownerButton=null;
    }
    private boolean confirmKey(View.OnKeyListener handler,View v,int key,KeyEvent event){
        if(key!=KeyEvent.KEYCODE_BUTTON_A)return false;
        if(touching)return true;
        if(event.getAction()==KeyEvent.ACTION_DOWN && event.getRepeatCount()==0){
            cancelKey();
            if(!v.isFocused()||!hasWindowFocus()||!isShown())return true;
            ownerButton=v;
            ownerTime=event.getDownTime();
            ownerDevice=event.getDeviceId();
        }else if(event.getAction()==KeyEvent.ACTION_UP){
            if(ownerButton!=v || ownerDevice!=event.getDeviceId() ||
                    ownerTime!=event.getDownTime())return true;
            ownerButton=null;
            if(!v.isFocused()||!isShown()){v.setPressed(false);return true;}
        }else return true;
        return handler.onKey(v,key,event);
    }
    @Override public boolean dispatchTouchEvent(MotionEvent e){
        int action=e.getActionMasked();
        if(action==MotionEvent.ACTION_DOWN){cancelKey();touching=true;}
        boolean handled=super.dispatchTouchEvent(e);
        if(!handled||action==MotionEvent.ACTION_UP||action==MotionEvent.ACTION_CANCEL)touching=false;
        return handled;
    }

    // Both sticks and the hat work before the WebView has drawn a single frame.
    // Only one vertical step per excursion. A horizontal gesture never selects.
    boolean stick(MotionEvent event){
        if(!isShown()||!hasWindowFocus()||event.getAction()!=MotionEvent.ACTION_MOVE||
                !event.isFromSource(InputDevice.SOURCE_CLASS_JOYSTICK))return false;
        if(touching)return true;
        float y=event.getAxisValue(MotionEvent.AXIS_Y);
        float right=event.getAxisValue(MotionEvent.AXIS_RZ);
        float hat=event.getAxisValue(MotionEvent.AXIS_HAT_Y);
        if(Math.abs(right)>Math.abs(y))y=right;
        if(Math.abs(hat)>Math.abs(y))y=hat;
        float x=Math.max(Math.abs(event.getAxisValue(MotionEvent.AXIS_X)),
                Math.max(Math.abs(event.getAxisValue(MotionEvent.AXIS_Z)),
                         Math.abs(event.getAxisValue(MotionEvent.AXIS_HAT_X))));
        if(Math.max(x,Math.abs(y))<.34f)centered=true;
        if(!centered||Math.max(x,Math.abs(y))<.64f)return true;
        centered=false;
        if(x>=Math.abs(y))return true;
        clearPress();
        Button[] order={apps,library,controls,retry,home};
        int step=y>0?1:-1;
        for(int i=0;i<order.length;i++){
            if(!order[i].hasFocus())continue;
            for(int n=i+step;n>=0&&n<order.length;n+=step){
                if(order[n].isShown()&&order[n].isEnabled()){
                    order[n].requestFocusFromTouch();break;
                }
            }
            return true;
        }
        focusAction();
        return true;
    }
    void clearPress(){touching=false;cancelKey();apps.setPressed(false);library.setPressed(false);controls.setPressed(false);retry.setPressed(false);home.setPressed(false);}
}

package dev.thor.home;

import android.app.Activity;
import android.app.Presentation;
import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.Bitmap;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.hardware.display.DisplayManager;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.text.TextUtils;
import android.view.*;
import android.widget.*;
import java.util.function.Consumer;
import static android.view.KeyEvent.*;

/** Main-thread boundary for Android controller and multi-display APIs. */
final class Hardware implements DisplayManager.DisplayListener {
    private final Activity host;
    private final Consumer<String> input;
    private final Consumer<Boolean> docked;
    private final Consumer<FrameLayout> secondary;
    private final DisplayManager displays;
    private final SharedPreferences bindings;
    private final Handler main = new Handler(Looper.getMainLooper());
    private boolean active, closed, hidden;
    boolean panelEnabled=true;
    private Boolean lastDock;
    boolean externalDisplay;
    // The startup policy is read after onStart. A native-only launch must
    // never flash a placeholder or keep the lower screen over another app.
    private String mode = "off", learning, held;
    private long lastRepeat;
    private int lastDevice;
    private String title = "", subtitle = "";
    private Bitmap artwork;
    private Presentation companion, tv;
    private TextView heading, caption, initial;
    private ImageView cover, mirror;
    private ArtPanel panelRoot;
    private CompanionIdle gamePanel;
    private FrameLayout interactive;
    private boolean idleDim=true,gameTools=true,watching;
    private int idleLevel=15,idleDelay=5,blackAfter;
    private boolean companionMotion;
    private int panelBottom;
    private final DisplayManager.DisplayListener gameDisplayListener=new DisplayManager.DisplayListener(){
        public void onDisplayAdded(int id){verify();}
        public void onDisplayRemoved(int id){verify();}
        public void onDisplayChanged(int id){verify();}
        private void verify(){if(!canUseCompanion())endGame();}
    };
    void idleOptions(boolean dim,int level,int delay,boolean tools,boolean animate,int minutes){
        blackAfter=minutes;
        companionMotion=animate;
        endGame();
        idleDim=dim;idleLevel=validIdleLevel(level,15);idleDelay=delay;gameTools=tools;
    }
    private boolean canUseCompanion(){
        if(closed||host.isFinishing()||companion==null||!companion.isShowing()||
                gamePanel==null||interactive==null||interactive.getChildCount()!=0||
                !panelEnabled||hidden||"off".equals(mode)||"tv".equals(mode))return false;
        Display lower=companion.getDisplay();
        Display upper=host.getWindowManager().getDefaultDisplay();
        if(!lower.isValid()||lower.getState()!=Display.STATE_ON||
                lower.getDisplayId()!=lowerDisplayId()||!upper.isValid()||
                upper.getDisplayId()!=Display.DEFAULT_DISPLAY||upper.getState()!=Display.STATE_ON)return false;
        for(Display d:displays.getDisplays()){
            if(d.getDisplayId()!=upper.getDisplayId()&&d.getDisplayId()!=lower.getDisplayId()
                    &&d.isValid()&&d.getState()==Display.STATE_ON&&
                    (d.getFlags()&Display.FLAG_PRESENTATION)!=0)return false;
        }
        return true;
    }
    // Set only for a successful handoff. Every launch supplies its own options.
    private String nextNotebook;
    private boolean nextStartBlack;

    void stageNotebook(String key, boolean black) {
        nextNotebook = key;
        nextStartBlack = black;
    }

    private String nextFace="", playingFace="";
    private boolean nextStill;

    private int nextDelay, nextBlack, nextRate=100, nextLevel=15;

    private static int validIdleLevel(int value,int fallback){
        switch(value){
            case 3: case 5: case 8: case 10: case 12: case 15: case 18: case 20:
                return value;
            default: return fallback;
        }
    }

    private long artTime(long activeMillis){
        return activeMillis*nextRate/100L;
    }

    void stageCompanion(String face,boolean still,int seconds,int minutes,int rate,int level){
        nextLevel=validIdleLevel(level,idleLevel);
        nextRate=(rate==50||rate==75)?rate:100;
        switch(seconds){
            case 5: case 15: case 30: case 45: case 60: case 90: case 120: case 180:
                nextDelay=seconds;
                break;
            default: nextDelay=idleDelay;
        }
        switch(minutes){
            case 0: case 1: case 3: case 5: case 15:
                nextBlack=minutes;
                break;
            default: nextBlack=blackAfter;
        }
        nextFace=("Gallery".equals(face)||"Spotlight".equals(face)||"Cartridge".equals(face)) ? face : "";
        nextStill=still;
    }
    private boolean useSpotlight(){
        return playingFace.isEmpty()?spotlight:"Spotlight".equals(playingFace);
    }
    private boolean useGallery(){
        return playingFace.isEmpty()?gallery:"Gallery".equals(playingFace);
    }

    void beginGame(){
        String notebook = nextNotebook;
        boolean black = nextStartBlack;
        endGame();
        if(!canUseCompanion())return;
        displays.registerDisplayListener(gameDisplayListener,main);
        watching=true;
        android.os.PowerManager power=host.getSystemService(android.os.PowerManager.class);
        playingFace=nextFace;
        boolean animate=!nextStill && companionMotion && android.animation.ValueAnimator.areAnimatorsEnabled() &&
                (power==null || !power.isPowerSaveMode());
        gamePanel.configureMotion(animate,panelRoot::refreshPlayback);
        gamePanel.start(gameTools,idleDim,nextLevel,nextDelay,nextBlack,notebook,black);
        if (gamePanel.inSession()) panelRoot.startSession();
        layoutGame();
    }
    private void layoutGame(){
        if(panelRoot==null||gamePanel==null)return;
        int pad=gamePanel.controlHeight();
        if (gamePanel.inSession()) {
            panelRoot.setTranslationY(0);
            panelRoot.invalidate();
            return;
        }
        panelRoot.setTranslationY(-pad*.35f);
        labels.setPadding(labels.getPaddingLeft(),0,labels.getPaddingRight(),panelBottom+pad/2);
        panelRoot.requestLayout();
    }
    void endGame(){
        nextNotebook = null;
        nextStartBlack = false;
        playingFace="";
        if(watching){displays.unregisterDisplayListener(gameDisplayListener);watching=false;}
        if (panelRoot!=null) panelRoot.finishSession();
        if(gamePanel!=null&&gamePanel.inSession()){
            gamePanel.stop();
            setLabels(showLabels);
            layoutGame();
        }
    }
    private LinearLayout labels;
    private int accent=0xff45dcc4;
    private boolean showLabels=true;

    private boolean companionDark;
    private boolean gallery,spotlight;

    void panelStyle(String hex,boolean show,boolean dark,boolean fullArt,boolean immersiveArt){
        boolean changedFace = spotlight != immersiveArt || gallery != fullArt;
        spotlight=immersiveArt;
        gallery=fullArt;
        int next=0xff45dcc4;
        if(hex!=null && hex.matches("#[0-9a-fA-F]{6}")) next=Color.parseColor(hex);
        if(!changedFace && next==accent && show==showLabels && companionDark==dark)return;
        companionDark=dark;
        showLabels=show;
        accent=next;
        paintPanel();
    }
    private void paintPanel(){
        if(gamePanel!=null)gamePanel.style(accent, companionDark);
        if(panelRoot==null)return;
        int r=Color.red(accent),g=Color.green(accent),b=Color.blue(accent);
        caption.setTextColor(Color.rgb(160+r/3,160+g/3,160+b/3));
        initial.setBackground(tile(accent,0xff223464));
        panelRoot.refreshColor();
        setLabels(showLabels);
    }

    private GradientDrawable tile(int from,int to){
        GradientDrawable shape=new GradientDrawable(GradientDrawable.Orientation.TL_BR,new int[]{from,to});
        shape.setCornerRadius(panelRoot.getHeight()*.04f);
        return shape;
    }

    private void setLabels(boolean show){
        labels.setVisibility(show?View.VISIBLE:View.GONE);
        panelRoot.refreshPlayback();
        panelRoot.invalidate();
        panelRoot.requestLayout();
    }

    /** The static game surface updates at minute boundaries. Only its object layer moves. */
    private final class ArtPanel extends FrameLayout {
        private final android.graphics.Paint brush=new android.graphics.Paint(android.graphics.Paint.ANTI_ALIAS_FLAG);
        private android.graphics.RadialGradient light;
        private final PlayStatus status = new PlayStatus(NativeType.round(getContext()));
        private final Spotlight cinema = new Spotlight();
        private final CompanionArt artworkFace = new CompanionArt();
        // Invalidate only the spinning object. The scenic background, time and
        // title stay in the parent's display list, even at native resolution.
        private final class Spinner extends View {
            private final Turntable turntable = new Turntable();
            private final Runnable frame = this::invalidate;
            private long elapsed, since;
            private boolean moving;

            Spinner(Context context) { super(context); }

            void pause() {
                removeCallbacks(frame);
                if (moving) elapsed += SystemClock.uptimeMillis() - since;
                moving = false;
            }

            void refresh() {
                pause();
                if (!playing() || !gamePanel.motionAllowed()) elapsed = 0;
                invalidate();
            }

            @Override protected void onDraw(android.graphics.Canvas canvas) {
                removeCallbacks(frame);
                if (!playing() || !gamePanel.showingArt() || labels.getVisibility()!=VISIBLE || !isShown() ||
                        getWindowVisibility()!=VISIBLE) {
                    pause();
                    return;
                }
                boolean animate = gamePanel.motionAllowed() && !gamePanel.dimmed();
                long now = SystemClock.uptimeMillis();
                if (animate && !moving) since = now;
                if (!animate) pause();
                moving = animate;

                float room = getHeight()-Math.min(getHeight()/3,gamePanel.controlHeight());
                float unit = Math.min(getWidth()/424f,room/300f);
                float scale = useSpotlight() ? unit*.8f : unit*.96f;
                Bitmap active = artwork!=null && !artwork.isRecycled() ? artwork : null;
                boolean framed = useGallery() && !useSpotlight() && active!=null;
                canvas.save();
                canvas.translate(getWidth()*.5f,room*.5f - (framed ? 24 : 23)*unit);
                canvas.scale(scale,scale);
                turntable.draw(canvas,artworkFace,active,accent,companionDark,framed,
                        artTime(elapsed + (moving ? now-since : 0)));
                canvas.restore();
                // Follow this display's vsync. artTime scales the motion,
                // so a slower title keeps the same frame cadence.
                if (moving) postOnAnimation(frame);
            }

            @Override protected void onDetachedFromWindow() {
                pause();
                super.onDetachedFromWindow();
            }
        }

        private final Spinner spinner;
        private long started;
        private boolean presenting;
        private boolean playing() {
            return presenting && panelRoot==this && gamePanel!=null && gamePanel.inSession();
        }
        // Keep time visible while dimmed, but avoid waking a fully black
        // display or polling battery telemetry behind an opaque app sheet.
        private boolean clockScheduled;
        private boolean showStatus() {
            return playing() && gamePanel.showingArt() && !gamePanel.blackedOut()
                    && labels.getVisibility()==VISIBLE && isShown() && getWindowVisibility()==VISIBLE;
        }
        private final Runnable minute = new Runnable() {
            @Override public void run() {
                clockScheduled = false;
                if (!showStatus()) return;
                long now = System.currentTimeMillis();
                status.clock = android.text.format.DateFormat.getTimeFormat(getContext()).format(new java.util.Date(now));
                status.battery = -1;
                status.charging = false;
                try {
                    android.os.BatteryManager meter = getContext().getSystemService(android.os.BatteryManager.class);
                    if (meter != null) {
                        status.battery = meter.getIntProperty(android.os.BatteryManager.BATTERY_PROPERTY_CAPACITY);
                        status.charging = meter.isCharging();
                    }
                } catch (RuntimeException unavailable) { /* Keep the clock on devices without telemetry. */ }
                invalidate();
                // Align both the device clock and the elapsed-play counter.
                long played = SystemClock.elapsedRealtime()-started;
                clockScheduled = postDelayed(this,60000-Math.max(now%60000,played%60000));
            }
        };
        void refreshPlayback() {
            if (playing() && gamePanel.blackedOut()) spinner.pause();
            else spinner.refresh();
            if (showStatus()) {
                if (!clockScheduled) minute.run();
            } else if (clockScheduled) {
                removeCallbacks(minute);
                clockScheduled = false;
            }
        }
        void startSession() {
            presenting=true;
            started=SystemClock.elapsedRealtime();
            refreshPlayback();
            invalidate();
        }
        void finishSession() {
            if (!presenting) return;
            presenting=false;
            refreshPlayback();
            invalidate();
        }
        @Override protected void onWindowVisibilityChanged(int visibility) {
            super.onWindowVisibilityChanged(visibility);
            if (presenting) refreshPlayback();
        }
        @Override protected void onVisibilityChanged(View changed, int visibility) {
            super.onVisibilityChanged(changed, visibility);
            if (presenting) refreshPlayback();
        }
        @Override protected void onDetachedFromWindow() {
            finishSession();
            super.onDetachedFromWindow();
        }
        @Override protected void dispatchDraw(android.graphics.Canvas canvas) {
            if (playing()) drawChild(canvas,spinner,getDrawingTime());
            else super.dispatchDraw(canvas);
        }
        ArtPanel(Context c) {
            super(c);
            setWillNotDraw(false);
            spinner=new Spinner(c);
            DisplayPace.bind(spinner);
            addView(spinner,-1,-1);
        }
        void refreshColor(){
            int h=getHeight();
            if(h==0)return;
            light=new android.graphics.RadialGradient(getWidth()*.5f,h*.39f,h*.8f,
                new int[]{accent,0xff122345,0xff060b19},new float[]{0,.57f,1},android.graphics.Shader.TileMode.CLAMP);
            invalidate();
        }
        @Override protected void onSizeChanged(int w,int h,int oldW,int oldH){
            super.onSizeChanged(w,h,oldW,oldH);
            if(panelRoot!=this)return;
            refreshColor();
            initial.setBackground(tile(accent,0xff223464));
            heading.setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX,h*.07f);
            caption.setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX,h*.041f);
            initial.setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX,h*.30f);
            caption.setPadding(h/24,0,h/24,0);
            caption.setBackground(tile(0x12ffffff,0x12ffffff));
        }
        @Override protected void onDraw(android.graphics.Canvas canvas){
            super.onDraw(canvas);
            if (playing()) {
                boolean details = labels.getVisibility() == VISIBLE;
                if (useSpotlight() && (details || artwork == null || artwork.isRecycled())) {
                    // A launcher icon is a badge, not a full-size background.
                    Bitmap poster = "Android".equals(subtitle) ? null : artwork;
                    cinema.draw(canvas,getWidth(),getHeight(),gamePanel.controlHeight(),poster,
                        title,subtitle,(SystemClock.elapsedRealtime()-started)/60000,accent,
                        companionDark,details,status);
                    return;
                }
                artworkFace.drawBase(canvas,getWidth(),getHeight(),gamePanel.controlHeight(),accent,
                    companionDark,labels.getVisibility()==VISIBLE,artwork,title,subtitle,
                    (SystemClock.elapsedRealtime()-started)/60000,status);
                return;
            }
            int h=getHeight();
            brush.setShader(light);
            brush.setStyle(android.graphics.Paint.Style.FILL);
            canvas.drawPaint(brush);
            brush.setShader(null);
            brush.setStyle(android.graphics.Paint.Style.STROKE);
            brush.setStrokeWidth(Math.max(1,h*.002f));
            for(int n=0;n<3;n++){
                brush.setColor(Color.argb(48-n*15,177,248,255));
                canvas.drawCircle(getWidth()*.5f,h*.39f,h*(.39f+n*.11f),brush);
            }
        }
        @Override protected void onLayout(boolean changed,int l,int t,int r,int b){
            super.onLayout(changed,l,t,r,b);
            if(panelRoot!=this)return;
            int w=r-l,h=b-t;
            boolean show=labels.getVisibility()==VISIBLE;
            int cx=w/2,cy=Math.round(h*(show?.39f:.5f));
            int side=Math.min(w/2,Math.round(h*.275f));
            initial.layout(cx-side,cy-side,cx+side,cy+side);
            if(artwork!=null){
                float scale=Math.min(w*(show?.88f:1)/artwork.getWidth(),h*(show?.61f:1)/artwork.getHeight());
                int x=Math.round(artwork.getWidth()*scale/2),y=Math.round(artwork.getHeight()*scale/2);
                cover.layout(cx-x,cy-y,cx+x,cy+y);
                cover.invalidateOutline();
            }
        }
    }

    void focusLost(){
        cancelTestKey();
        cancelInput();
        if(mirror!=null)mirror.setImageDrawable(null);
    }

    Hardware(Activity a, Consumer<String> input, Consumer<Boolean> docked, Consumer<FrameLayout> secondary) {
        this.secondary=secondary;
        host = a;
        this.input = input;
        this.docked = docked;
        displays = a.getSystemService(DisplayManager.class);
        bindings = a.getSharedPreferences("controller", Context.MODE_PRIVATE);
    }

    void start() {
        if (active || closed) return;
        active = true;
        displays.registerDisplayListener(this, main);
        update();
    }

    void stop() {
        if (!active) return;
        active = false;
        cancelTestKey();
        displays.unregisterDisplayListener(this);
        cancelInput();
        stopMirror();
        // Only the game panel, its minute and dim callbacks, and display watcher remain.
    }

    void destroy() {
        stop();
        closed = true;
        releasePanel();
        artwork = null;
        main.removeCallbacksAndMessages(null);
    }

    void mode(String value) {
        if (closed) return;
        endGame();
        mode = value;
        hidden = false;
        if ("off".equals(mode)) releasePanel();
        if (active) update();
    }

    void card(String name, String detail, Bitmap art) {
        if (closed) return;
        title = name;
        subtitle = detail;
        if (panelRoot!=null) panelRoot.artworkFace.identify(detail);
        artwork = art;
        if (panelRoot!=null) panelRoot.spinner.refresh();
        if (cover != null) {
            cover.setImageBitmap(art);
            initial.setVisibility(art==null?View.VISIBLE:View.GONE);
            initial.setText(name.isEmpty()?"✦":name.substring(0,name.offsetByCodePoints(0,1)));
            panelRoot.requestLayout();
            heading.setText(name);
            caption.setText(detail);
            panelRoot.invalidate();
        }
    }

    void refresh() { update(); }
    Runnable onPaceChanged;

    public void onDisplayChanged(int id) {
        update();
        refreshPace();
    }

    void refreshPace() {
        DisplayPace.prefer(host.getWindow());
        if (companion != null) DisplayPace.prefer(companion.getWindow(), companion.getDisplay());
        if (tv != null) DisplayPace.prefer(tv.getWindow(), tv.getDisplay());
        if (panelRoot != null) DisplayPace.refresh(panelRoot.spinner);
        if (onPaceChanged != null) onPaceChanged.run();
    }

    String refreshReport() {
        return DisplayPace.describe("Main",host.getWindowManager().getDefaultDisplay())
             + DisplayPace.describe("Companion",companion == null ? null : companion.getDisplay())
             + DisplayPace.describe("TV",tv == null ? null : tv.getDisplay());
    }
    public void onDisplayAdded(int id) { update(); }
    public void onDisplayRemoved(int id) { update(); }

    int lowerDisplayId(){
        int own=host.getWindowManager().getDefaultDisplay().getDisplayId();
        for(Display d:displays.getDisplays()){
            if(!d.isValid()||d.getDisplayId()==own||d.getDisplayId()==Display.DEFAULT_DISPLAY||
               d.getState()==Display.STATE_OFF||(d.getFlags()&Display.FLAG_PRIVATE)!=0)continue;
            Display.Mode size=d.getMode();
            int w=size.getPhysicalWidth(),h=size.getPhysicalHeight();
            if(Math.max(w,h)==1240&&Math.min(w,h)==1080)return d.getDisplayId();
        }
        return -1;
    }

    private void update() {
        if (!active || closed || host.isFinishing()) return;
        Display panel = null, external = null;
        boolean onTv = false;
        int own = host.getWindowManager().getDefaultDisplay().getDisplayId();
        for (Display d : displays.getDisplays()) {
            if (!d.isValid() || d.getDisplayId() == Display.DEFAULT_DISPLAY ||
                    (d.getFlags() & Display.FLAG_PRIVATE) != 0 || d.getState() == Display.STATE_OFF) continue;
            Display.Mode m = d.getMode();
            int w = Math.max(m.getPhysicalWidth(), m.getPhysicalHeight());
            int h = Math.min(m.getPhysicalWidth(), m.getPhysicalHeight());
            // AYN Thor lower AMOLED is 1240 x 1080. Never route artwork to an arbitrary TV.
            if (w == 1240 && h == 1080) {
                if (d.getDisplayId() != own) panel = d;
            } else if (w >= 1.33 * h && (d.getFlags() & Display.FLAG_PRESENTATION) != 0) {
                // Android can move the activity itself onto an external screen.
                // Select the TV layout there, without mirroring back into that window.
                if (d.getDisplayId() == own) onTv = true;
                // DisplayManager order can change after a mode switch. Retain a live
                // mirror instead of moving it to another connected display.
                else if (same(tv, d) || (external == null ||
                        (!same(tv, external) && d.getDisplayId() < external.getDisplayId()))) external = d;
            }
        }
        // Force-handheld changes the layout, never the privacy boundary.
        boolean previousExternal=externalDisplay;
        externalDisplay=onTv || external!=null;
        if (!panelEnabled || hidden || "off".equals(mode)) panel = null;
        if (!same(companion, panel)) {
            releasePanel();
            if (panel != null) openPanel(panel);
        }
        boolean dock = "tv".equals(mode) || (!"handheld".equals(mode) && (onTv || external != null));
        if (onTv || !"tv".equals(mode)) external = null;  // System mirroring is preferred in auto mode.
        if (!same(tv, external)) {
            stopMirror();
            if (external != null) openMirror(external);
        }
        if (lastDock == null || lastDock != dock || previousExternal!=externalDisplay) {
            lastDock = dock;
            docked.accept(dock);
        }
    }

    private static boolean same(Presentation p, Display d) {
        return p == null ? d == null : d != null && p.isShowing() && p.getDisplay().isValid()
                && p.getDisplay().getDisplayId() == d.getDisplayId();
    }

    private Presentation window(Display d) {
        Presentation p = new Presentation(host, d);
        p.setCancelable(false);
        Window w = p.getWindow();
        DisplayPace.prefer(w,d);
        w.addFlags(WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE);
        w.getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_FULLSCREEN |
                View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY);
        return p;
    }

    private void releasePanel() {
        endGame();
        gamePanel=null;
        interactive=null;
        if (companion != null) {
            Presentation old=companion;
            companion=null;
            secondary.accept(null);
            old.dismiss();
        }
        companion = null;
        heading = caption = initial = null;
        panelRoot = null;
        labels = null;
        cover = null;
    }

    // A paused Home must never fall back to launching over the running game.
    private boolean launchCompanionApp(android.content.Intent app) {
        if (!canUseCompanion() || !gamePanel.inSession() || !gamePanel.isShown()) return false;
        int id = companion.getDisplay().getDisplayId();
        try {
            android.app.ActivityManager manager = host.getSystemService(android.app.ActivityManager.class);
            if (id == Display.DEFAULT_DISPLAY || manager == null ||
                    !manager.isActivityStartAllowedOnDisplay(host, id, app)) return false;
            if (!canUseCompanion() || id != lowerDisplayId()) return false;
            host.startActivity(app, android.app.ActivityOptions.makeBasic().setLaunchDisplayId(id).toBundle());
        } catch (RuntimeException denied) {
            return false;
        }
        hidden = true;
        releasePanel();
        return true;
    }

    private void openPanel(Display panel) {
        try {
            companion = window(panel);
            Context c = companion.getContext();
            ArtPanel root = new ArtPanel(c);
            panelRoot = root;
            initial = new TextView(c);
            initial.setTextColor(Color.WHITE);
            initial.setGravity(Gravity.CENTER);
            initial.setTypeface(NativeType.round(c));
            root.addView(initial,-1,-1);
            cover = new ImageView(c);
            cover.setScaleType(ImageView.ScaleType.FIT_CENTER);
            cover.setOutlineProvider(new ViewOutlineProvider(){
                @Override public void getOutline(View v,android.graphics.Outline outline){
                    outline.setRoundRect(0,0,v.getWidth(),v.getHeight(),
                        labels!=null && labels.getVisibility()==View.VISIBLE?root.getHeight()*.04f:0);
                }
            });
            cover.setClipToOutline(true);
            root.addView(cover,-1,-1);
            labels = new LinearLayout(c);
            labels.setOrientation(LinearLayout.VERTICAL);
            labels.setGravity(Gravity.CENTER_HORIZONTAL|Gravity.BOTTOM);
            int h=panel.getMode().getPhysicalHeight();
            panelBottom=h/13;
            labels.setPadding(h/21,0,h/21,panelBottom);
            heading = new TextView(c);
            heading.setTextColor(Color.WHITE);
            heading.setTypeface(NativeType.round(c));
            heading.setMaxLines(1);
            heading.setEllipsize(TextUtils.TruncateAt.END);
            heading.setPadding(0,0,0,h/50);
            caption = new TextView(c);
            caption.setTypeface(NativeType.round(c));
            caption.setMaxLines(1);
            caption.setGravity(Gravity.CENTER);
            caption.setMinHeight(h/14);
            caption.setEllipsize(TextUtils.TruncateAt.END);
            labels.addView(heading,-2,-2);
            labels.addView(caption,-2,-2);
            root.addView(labels,-1,-1);
            paintPanel();
            root.setOnClickListener(v -> {
                if (panelRoot==v){setLabels(!labels.isShown());if(gamePanel!=null)gamePanel.refresh();}
            });
            root.setOnLongClickListener(v -> { hidden = true; releasePanel(); return true; });
            FrameLayout slot=new FrameLayout(c);
            FrameLayout stack=new FrameLayout(c);
            interactive=slot;
            gamePanel=new CompanionIdle(root,this::canUseCompanion,
                ()->labels.getVisibility()==View.VISIBLE,()->setLabels(!labels.isShown()),
                ()->{hidden=true;releasePanel();}, this::launchCompanionApp);
            gamePanel.style(accent, companionDark);
            stack.addView(gamePanel,-1,-1);
            stack.addView(slot,-1,-1);
            Presentation opened=companion;
            opened.setOnDismissListener(d->{ if(companion==opened)releasePanel(); });
            companion.setContentView(stack);
            card(title, subtitle, artwork);
            companion.show();
            secondary.accept(slot);
        } catch (WindowManager.InvalidDisplayException | WindowManager.BadTokenException | SecurityException e) {
            releasePanel();
        }
    }

    private void openMirror(Display external) {
        try {
            tv = window(external);
            mirror = new ImageView(tv.getContext());
            mirror.setScaleType(ImageView.ScaleType.FIT_CENTER);
            mirror.setBackgroundColor(Color.BLACK);
            tv.setContentView(mirror);
            tv.show();
            main.post(copyFrame);
        } catch (WindowManager.InvalidDisplayException | WindowManager.BadTokenException | SecurityException e) {
            stopMirror();
        }
    }

    private void stopMirror() {
        main.removeCallbacks(copyFrame);
        if (tv != null) tv.dismiss();
        tv = null;
        mirror = null;
        front = back = null;
    }

    private Bitmap front, back;
    private final Runnable copyFrame = this::copy;
    private void copy() {
        ImageView target = mirror;
        if (target == null || !active || !tv.isShowing()) return;
        Window window = host.getWindow();
        View view = window.getDecorView();
        final int sourceWidth = view.getWidth(), sourceHeight = view.getHeight();
        int w = sourceWidth, h = sourceHeight;
        if ((window.getAttributes().flags & WindowManager.LayoutParams.FLAG_SECURE) != 0 ||
                !host.hasWindowFocus() || w <= 0 || h <= 0) {
            target.setImageDrawable(null);
            main.postDelayed(copyFrame, 200);
            return;
        }
        float scale = Math.min(1f, 1280f / Math.max(w,h));
        w = Math.max(1, Math.round(w * scale));
        h = Math.max(1, Math.round(h * scale));
        if (back == null || back.getWidth() != w || back.getHeight() != h)
            back = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888);
        try {
            PixelCopy.request(window, back, result -> {
                if (target != mirror || !active) return;
                // A resize or rotation can complete while PixelCopy is in flight.
                // Discard the old geometry; the next frame resizes the back buffer.
                if (result == PixelCopy.SUCCESS && view.getWidth() == sourceWidth &&
                        view.getHeight() == sourceHeight && host.hasWindowFocus() &&
                        (window.getAttributes().flags & WindowManager.LayoutParams.FLAG_SECURE) == 0) {
                    Bitmap last = front;
                    front = back;
                    back = last;
                    target.setImageBitmap(front);
                } else target.setImageDrawable(null);
                main.postDelayed(copyFrame, result == PixelCopy.SUCCESS ? 42 : 300);
            }, main);
        } catch (IllegalArgumentException e) {
            main.postDelayed(copyFrame, 200);
        }
    }

    private final Runnable timeout = this::mappingExpired;
    private void mappingExpired() {
        if (learning == null) return;
        boolean quick = "quick".equals(learning);
        finishLearning();
        Toast.makeText(host, quick
            ? "No button detected. Try a spare key or tap Quick panel."
            : "No button detected. Mapping unchanged.", Toast.LENGTH_LONG).show();
    }
    org.json.JSONObject exportControls(){
        return new org.json.JSONObject(bindings.getAll());
    }

    void importControls(org.json.JSONObject map){
        if(map==null)return;
        SharedPreferences.Editor edit=bindings.edit().clear();
        java.util.Iterator<String> keys=map.keys();
        while(keys.hasNext()){
            String k=keys.next(),v=map.optString(k);
            if(k.length()<300 && v.matches("a|b|x|y|l|r|l2|r2|start|select|l3|r3|left|right|up|down|quick|swap"))
                edit.putString(k,v);
        }
        edit.apply();
    }

    void learn(String action) {
        cancelTestKey();
        cancelInput();
        if ("reset".equals(action)) {
            bindings.edit().clear().apply();
            input.accept("mappingChanged");
            Toast.makeText(host, "Default controls restored", Toast.LENGTH_SHORT).show();
        } else if (action != null && !action.isEmpty()) {
            learning = action;
            Toast.makeText(host, "Press an available button for " + action + " within 10 seconds", Toast.LENGTH_LONG).show();
            main.postDelayed(timeout, 10000);
        }
    }

    private void cancelInput() {
        triggers.clear();
        finishLearning();
    }

    private void finishLearning() {
        main.removeCallbacks(timeout);
        main.removeCallbacks(repeat);
        learning = held = null;
    }

    private void assign(String key) {
        bindings.edit().putString(key, learning).apply();
        input.accept("mappingChanged");
        Toast.makeText(host, "quick".equals(learning)
            ? "Quick panel assigned. Press again from Home."
            : "Assigned " + learning, Toast.LENGTH_SHORT).show();
        finishLearning(); // Preserve held triggers until both reports release.
    }

    boolean filteredAyn() {
        if (testResult != null) {
            finishTest("filtered");
            return true;
        }
        return learning != null;
    }

    // Some gamepads send both a button and an axis for a single physical pull.
    private static final class Trigger {
        boolean digital, analog;
        long released = -1;
        boolean edge(boolean button, float value, long time) {
            boolean down = digital || analog;
            if (button) digital = value > 0;
            else if (value >= .60f) analog = true;
            else if (value <= .30f) analog = false;
            if (down && !digital && !analog) released = time;
            return !down && (digital || analog) && (released < 0 || time - released >= 45);
        }
    }

    private final android.util.SparseArray<Trigger[]> triggers = new android.util.SparseArray<>();

    private void trigger(InputEvent event, boolean right, boolean button, float value, long time, boolean captureBatch) {
        int id = event.getDeviceId();
        Trigger[] pair = triggers.get(id);
        if (pair == null) {
            if (value < .60f) return;
            pair = new Trigger[]{new Trigger(), new Trigger()};
            triggers.put(id,pair);
        }
        if (!pair[right ? 1 : 0].edge(button,value,time)) return;
        InputDevice device = event.getDevice();
        int code = right ? KEYCODE_BUTTON_R2 : KEYCODE_BUTTON_L2;
        String key = (device == null ? "default" : device.getDescriptor()) + "/" + code;
        if (testResult != null) reportTest(key);
        else if (learning != null) assign(key);
        // The first edge can finish a test. Keep updating both edge trackers,
        // but suppress all remaining actions in the same Android motion batch.
        else if (!captureBatch) input.accept(bindings.getString(key, right ? "r2" : "l2"));
    }

    private static float sample(MotionEvent e, int axis, int history) {
        return history < 0 ? e.getAxisValue(axis) : e.getHistoricalAxisValue(axis,history);
    }

    private void axes(MotionEvent e, int history, boolean captureBatch) {
        long time = history < 0 ? e.getEventTime() : e.getHistoricalEventTime(history);
        trigger(e,false,false,Math.max(sample(e,MotionEvent.AXIS_LTRIGGER,history),
                sample(e,MotionEvent.AXIS_BRAKE,history)),time,captureBatch);
        trigger(e,true,false,Math.max(sample(e,MotionEvent.AXIS_RTRIGGER,history),
                sample(e,MotionEvent.AXIS_GAS,history)),time,captureBatch);
    }

    void dismissTestKey() {
        testResult = null;
        main.removeCallbacks(testTimeout);
    }

    private Consumer<String> testResult;
    private final Runnable testTimeout = () -> finishTest("timeout");
    private boolean swallowing;
    private int testDevice, testCode, testScan;

    void testKey(Consumer<String> result) {
        if (testResult != null) return;
        if (!active || closed || !host.hasWindowFocus() || learning != null) {
            result.accept("cancelled");
            return;
        }
        held = null;
        main.removeCallbacks(repeat);
        testResult = result;
        main.postDelayed(testTimeout, 10000);
    }

    private void finishTest(String status) {
        Consumer<String> result = testResult;
        if (result == null) return;
        testResult = null;
        main.removeCallbacks(testTimeout);
        result.accept(status);
    }

    boolean cancelTestKey() {
        if (testResult == null) return false;
        finishTest("cancelled");
        return true;
    }

    private void reportTest(String key) {
        finishTest("quick".equals(bindings.getString(key, null)) ? "mapped" : "detected");
    }

    private boolean testEvent(KeyEvent event) {
        int code = event.getKeyCode();
        boolean fresh = event.getAction() == ACTION_DOWN && event.getRepeatCount() == 0;
        // The result closes the dialog on down. Consume that press through up,
        // allowing a fresh press if the OS dropped the release during focus loss.
        if (swallowing && code == testCode && event.getDeviceId() == testDevice
                && event.getScanCode() == testScan) {
            if (fresh || event.getAction() == ACTION_UP) swallowing = false;
            if (!fresh) return true;
        }
        if (testResult == null) return false;
        if (code != KEYCODE_BACK && (event.isSystem() || code == KEYCODE_HOME || code == KEYCODE_POWER))
            return false;
        // Use the normal trigger edge tracker to deduplicate analog and digital reports.
        if (code == KEYCODE_BUTTON_L2 || code == KEYCODE_BUTTON_R2) return false;
        if (!fresh) return true;
        swallowing = true;
        testCode = code;
        testDevice = event.getDeviceId();
        testScan = event.getScanCode();
        if (code == KEYCODE_BACK || code == KEYCODE_BUTTON_B) {
            cancelTestKey();
        } else {
            InputDevice device = event.getDevice();
            String key = (device == null ? "default" : device.getDescriptor()) + "/" + code;
            if (code == KEYCODE_UNKNOWN) key += "/" + event.getScanCode();
            reportTest(key);
        }
        return true;
    }

    boolean key(KeyEvent event) {
        if (testEvent(event)) return true;
        int code = event.getKeyCode();
        if (event.isSystem() || code == KEYCODE_BACK || code == KEYCODE_HOME || code == KEYCODE_POWER)
            return false;
        if (code == KEYCODE_BUTTON_L2 || code == KEYCODE_BUTTON_R2) {
            if (event.getAction() == ACTION_UP || (event.getAction() == ACTION_DOWN && event.getRepeatCount() == 0))
                trigger(event,code == KEYCODE_BUTTON_R2,true,event.getAction() == ACTION_DOWN ? 1 : 0,event.getEventTime(),false);
            return true;
        }
        InputDevice device = event.getDevice();
        String key = (device == null ? "default" : device.getDescriptor()) + "/" + code;
        if (code == KEYCODE_UNKNOWN) key += "/" + event.getScanCode();
        if (learning != null && event.getAction() == ACTION_DOWN && event.getRepeatCount() == 0) {
            assign(key);
            return true;
        }
        String action = bindings.getString(key, null);
        String direction = direction(code);
        if (direction != null) {
            dpadKey(event, action == null ? direction : action);
            return true;
        }
        if (action == null) {
            switch (code) {
                case KEYCODE_DPAD_CENTER:
                case KEYCODE_BUTTON_A: action = "a"; break;
                case KEYCODE_BUTTON_B: action = "b"; break;
                case KEYCODE_BUTTON_X: action = "x"; break;
                case KEYCODE_BUTTON_Y: action = "y"; break;
                case KEYCODE_BUTTON_L1: action = "l"; break;
                case KEYCODE_BUTTON_R1: action = "r"; break;
                case KEYCODE_BUTTON_THUMBL: action = "l3"; break;
                case KEYCODE_BUTTON_THUMBR: action = "r3"; break;
                case KEYCODE_BUTTON_START: action = "start"; break;
                case KEYCODE_BUTTON_SELECT: action = "select"; break;
                default: return false;
            }
        }
        if (event.getAction() == ACTION_DOWN) {
            // Keep navigation repeat for remapped face and shoulder buttons.
            long now = SystemClock.uptimeMillis();
            if (event.getRepeatCount() == 0 || (arrow(action) && now - lastRepeat >= 96)) {
                input.accept(action);
                lastRepeat = now;
            }
        }
        return true;
    }

    // A single physical D-pad can arrive both as a key and as a HAT axis.
    // Once Android supplies keys, its repeat stream owns that press through up.
    private static final int DIGITAL = -1, HAT = MotionEvent.AXIS_HAT_X;
    private int source, physical;
    private int blockedHat, blockedDevice;
    private long releasedAt = -100;
    private final Runnable repeat = this::repeatDirection;

    private static boolean arrow(String action) {
        return "up".equals(action) || "down".equals(action) || "left".equals(action) || "right".equals(action);
    }

    private static String direction(int code) {
        switch (code) {
            case KEYCODE_DPAD_LEFT: return "left";
            case KEYCODE_DPAD_RIGHT: return "right";
            case KEYCODE_DPAD_UP: return "up";
            case KEYCODE_DPAD_DOWN: return "down";
            default: return null;
        }
    }

    void stopDirection() {
        if (held != null) releasedAt = SystemClock.uptimeMillis();
        held = null;
        main.removeCallbacks(repeat);
    }

    private void repeatDirection() {
        if (held == null || source == DIGITAL || !active || closed || !host.hasWindowFocus()
                || InputDevice.getDevice(lastDevice) == null) {
            stopDirection();
            return;
        }
        input.accept(held);
        main.postDelayed(repeat, 116);
    }

    private void dpadKey(KeyEvent event, String action) {
        int code = event.getKeyCode();
        boolean same = lastDevice == event.getDeviceId() && physical == code;
        if (event.getAction() == ACTION_UP) {
            if (same && source == DIGITAL) stopDirection();
            return;
        }
        if (event.getAction() != ACTION_DOWN || !active || closed || !host.hasWindowFocus()) return;
        long now = SystemClock.uptimeMillis();
        if (event.getRepeatCount() != 0) {
            if (same && source == DIGITAL && arrow(held) && now - lastRepeat >= 96) {
                input.accept(held);
                lastRepeat = now;
            }
            return;
        }
        boolean echo = same && source == HAT && (held != null || now - releasedAt < 45);
        if (echo && held != null) blockHat(lastDevice,code);
        main.removeCallbacks(repeat);
        lastDevice = event.getDeviceId();
        source = DIGITAL;
        physical = code;
        held = action;
        lastRepeat = now;
        if (!echo) input.accept(action);
    }

    // Keep both coordinates from one stick. Retain the current cardinal near
    // diagonals, but never repeat it after a reversal inside the release band.
    private int vector(MotionEvent e, int xAxis, int yAxis) {
        float x = e.getAxisValue(xAxis), y = e.getAxisValue(yAxis);
        if (!Float.isFinite(x) || !Float.isFinite(y)) return 0;
        float ax = Math.abs(x), ay = Math.abs(y);
        int horizontal = x < 0 ? KEYCODE_DPAD_LEFT : KEYCODE_DPAD_RIGHT;
        int vertical = y < 0 ? KEYCODE_DPAD_UP : KEYCODE_DPAD_DOWN;
        if (held != null && source == xAxis && lastDevice == e.getDeviceId()) {
            if (physical == horizontal && ax >= .34f && ax + .14f >= ay) return horizontal;
            if (physical == vertical && ay >= .34f && ay + .14f >= ax) return vertical;
        }
        return Math.max(ax,ay) < .62f ? 0 : ax >= ay ? horizontal : vertical;
    }

    // A second report after key-up must stay quiet until the hat centers or
    // turns, including on controllers that keep sending idle motion samples.
    private void blockHat(int device, int code) {
        blockedDevice = device;
        blockedHat = code;
    }

    private void navigate(MotionEvent event) {
        int id = event.getDeviceId();
        int axis = HAT;
        int code = vector(event,axis,MotionEvent.AXIS_HAT_Y);
        if (id == blockedDevice && code != blockedHat) blockedHat = 0;
        if (code != 0 && id == blockedDevice && code == blockedHat) return;
        if (code != 0 && ((swallowing && id == testDevice && code == testCode)
                || (id == lastDevice && code == physical && source == DIGITAL &&
                    (held != null || SystemClock.uptimeMillis() - releasedAt < 45)))) {
            blockHat(id, code);
            return;
        }
        if (code == 0) {
            axis = MotionEvent.AXIS_X;
            code = vector(event,axis,MotionEvent.AXIS_Y);
        }
        if (code == 0) {
            axis = MotionEvent.AXIS_Z;
            code = vector(event,axis,MotionEvent.AXIS_RZ);
        }
        if (code == 0) {
            if (id == lastDevice && source != DIGITAL) stopDirection();
            return;
        }
        if (id == lastDevice && physical == code && held != null && source == axis) return;
        String action = direction(code);
        if (axis == HAT) {
            InputDevice device = event.getDevice();
            String key = (device == null ? "default" : device.getDescriptor()) + "/" + code;
            action = bindings.getString(key, action);
        }
        boolean same = id == lastDevice && held != null && action.equals(held);
        main.removeCallbacks(repeat);
        held = action;
        lastDevice = id;
        physical = code;
        source = axis;
        if (!same) input.accept(action);
        if (arrow(action)) main.postDelayed(repeat, 330);
    }

    boolean motion(MotionEvent e) {
        if (!e.isFromSource(InputDevice.SOURCE_JOYSTICK)) return false;
        if (e.getActionMasked() == MotionEvent.ACTION_CANCEL) {
            if (lastDevice == e.getDeviceId()) stopDirection();
            if (blockedDevice == e.getDeviceId()) blockedHat = 0;
            triggers.remove(e.getDeviceId());
            return true;
        }
        if (e.getActionMasked() != MotionEvent.ACTION_MOVE) return false;
        if (!active || closed || !host.hasWindowFocus()) {
            stopDirection();
            return true;
        }
        // Preserve short trigger pulls within Android batches. Only the final
        // stick position owns navigation, never a historical intermediate angle.
        boolean mapping = learning != null || testResult != null;
        for (int i=0; i<e.getHistorySize(); i++) axes(e,i,mapping);
        axes(e,-1,mapping);
        if (!mapping) navigate(e);
        return true;
    }
}

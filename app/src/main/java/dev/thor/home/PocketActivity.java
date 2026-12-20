package dev.thor.home;

import android.app.Activity;
import android.content.ComponentName;
import android.content.Intent;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.ColorFilter;
import android.graphics.Paint;
import android.graphics.Rect;
import android.graphics.PixelFormat;
import android.graphics.drawable.Drawable;
import android.graphics.Typeface;
import android.os.Bundle;
import android.os.SystemClock;
import android.provider.Settings;
import android.text.TextUtils;
import android.util.LruCache;
import android.util.TypedValue;
import android.view.*;
import android.widget.*;
import java.util.Collections;
import java.util.List;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;

/** Local Android app drawer independent of the launcher renderer. */
public final class PocketActivity extends Activity {
    private final ExecutorService catalog=Executors.newSingleThreadExecutor();
    private final ExecutorService icons=Executors.newSingleThreadExecutor();
    private final LruCache<ComponentName,Bitmap> cache=new LruCache<>(6*1024*1024){
        @Override protected int sizeOf(ComponentName k,Bitmap b){return b.getAllocationByteCount();}
    };
    private PocketApps apps;
    private List<PocketApps.Entry> entries=Collections.emptyList();
    private final Tiles tiles=new Tiles();
    private GridView grid;
    private TextView status;
    private Button settings, back, find;
    private PocketSearch editor;
    private List<PocketApps.Entry> all = Collections.emptyList();
    private String query = "";
    private ComponentName beforeSearch;
    private int pageFrom = -1, pageTo;
    private boolean loaded, unavailable;
    private volatile int epoch;
    private int iconSize, tileHeight, restore;
    private boolean opening, resumed, headerUsed;
    private ComponentName restored, touched;
    private final PocketTap tap = new PocketTap();
    private int slop;
    private boolean catalogPending;
    private long focusedAt = -1;
    private boolean touching;
    private final PocketNavigator navigator = new PocketNavigator(this::navigating, this::move);

    // A posted callback from an old window, layout or catalogue cannot reopen input.
    private void nextFrame(){
        int version = tap.invalidate();
        if (!resumed || !hasWindowFocus() || catalogPending || entries.isEmpty()) return;
        grid.getViewTreeObserver().addOnPreDrawListener(new ViewTreeObserver.OnPreDrawListener(){
            @Override public boolean onPreDraw(){
                grid.getViewTreeObserver().removeOnPreDrawListener(this);
                if (version != tap.generation()) return true;
                Runnable present = () -> {
                    if (version != tap.generation() || !resumed || !hasWindowFocus() || !grid.isShown()) return;
                    if (grid.isLayoutRequested()) nextFrame();
                    else tap.presented(version, SystemClock.uptimeMillis());
                };
                if (grid.isHardwareAccelerated()) grid.getViewTreeObserver().registerFrameCommitCallback(present);
                else grid.postOnAnimation(present);
                return true;
            }
        });
        grid.invalidate();
    }

    @Override public void onWindowFocusChanged(boolean focus){
        super.onWindowFocusChanged(focus);
        if(!focus){
            navigator.reset();
            touching=false;
        }
        focusedAt = focus ? SystemClock.uptimeMillis() : -1;
        if (grid == null) return;
        for (int i=0; i<grid.getChildCount(); i++) grid.getChildAt(i).setPressed(false);
        nextFrame();
    }

    private boolean freshKey(KeyEvent event){
        long when=event.getDownTime(), now=SystemClock.uptimeMillis();
        return resumed && hasWindowFocus() && focusedAt >= 0 && when >= focusedAt &&
               PocketTap.timely(when,now,ViewConfiguration.getLongPressTimeout());
    }

    private final class KeyCap extends Drawable {
        final Paint paint=new Paint(Paint.ANTI_ALIAS_FLAG);
        final String letter;
        KeyCap(String label){
            letter=label;
            paint.setTextSize(dp(14));
            paint.setTextAlign(Paint.Align.CENTER);
            paint.setTypeface(Typeface.DEFAULT_BOLD);
            setBounds(0,0,dp(24),dp(24));
        }
        @Override public void draw(Canvas c){
            float x=getBounds().exactCenterX(),y=getBounds().exactCenterY();
            paint.setColor(PocketStyle.ACCENT);
            paint.setAlpha(alpha);
            c.drawCircle(x,y,getBounds().width()/2f,paint);
            paint.setColor(PocketStyle.ON_ACCENT);
            paint.setAlpha(alpha);
            c.drawText(letter,x,y-(paint.ascent()+paint.descent())*.5f,paint);
        }
        private int alpha=255;
        @Override public void setAlpha(int a){alpha=a;invalidateSelf();}
        @Override public void setColorFilter(ColorFilter f){paint.setColorFilter(f);invalidateSelf();}
        @Override public int getOpacity(){return PixelFormat.TRANSLUCENT;}
    }
    private void cue(TextView target, String letter){
        target.setCompoundDrawablesRelative(new KeyCap(letter),null,null,null);
        target.setCompoundDrawablePadding(dp(6));
    }

    private int dp(int n){return Math.round(n*getResources().getDisplayMetrics().density);}
    private TextView text(String title,int size){
        TextView v=new TextView(this);
        v.setText(title);
        v.setTextColor(PocketStyle.INK);
        v.setTextSize(size);
        v.setTypeface(Typeface.DEFAULT_BOLD);
        v.setMaxLines(1);
        v.setEllipsize(TextUtils.TruncateAt.END);
        return v;
    }
    private Button button(String title,View.OnClickListener listener){
        Button b=new Button(this,null,0);
        b.setId(View.generateViewId());
        b.setText(title);
        b.setTextSize(15);
        b.setTypeface(Typeface.DEFAULT_BOLD);
        b.setTextColor(PocketStyle.INK);
        b.setBackground(PocketStyle.button(this));
        b.setAllCaps(false);
        b.setGravity(Gravity.CENTER);
        b.setFocusable(true);
        b.setSingleLine(true);
        b.setMinWidth(dp(68));
        b.setPadding(dp(12),0,dp(12),0);
        b.setOnClickListener(listener);
        return b;
    }
    @Override protected void onCreate(Bundle state){
        super.onCreate(state);
        apps=new PocketApps(this);
        restore=state==null?0:state.getInt("position",0);
        if(state!=null)restored=state.getParcelable("component");
        LinearLayout root=new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setMotionEventSplittingEnabled(false);
        root.setBackground(PocketStyle.background());
        root.setFitsSystemWindows(true);
        LinearLayout header=new LinearLayout(this);
        header.setGravity(Gravity.CENTER_VERTICAL);
        header.setPadding(dp(18),dp(8),dp(14),dp(4));
        LinearLayout title=new LinearLayout(this);
        title.setOrientation(LinearLayout.VERTICAL);
        TextView heading=text("Android apps",24);
        heading.setAccessibilityHeading(true);
        heading.setAutoSizeTextTypeUniformWithConfiguration(14,24,1,TypedValue.COMPLEX_UNIT_SP);
        title.addView(heading,-1,dp(31));
        status=text("Finding apps…",13);
        status.setTextColor(PocketStyle.MUTED);
        status.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
        title.addView(status,-1,-2);
        header.addView(title,new LinearLayout.LayoutParams(0,-2,1));
        boolean wide=getResources().getConfiguration().screenWidthDp>=620 &&
            getResources().getConfiguration().fontScale<=1.5f;
        if(wide){
            TextView select=text("Select",15);
            cue(select,"A");
            select.setContentDescription("A to select");
            select.setGravity(Gravity.CENTER_VERTICAL);
            select.setPadding(0,0,dp(20),0);
            header.addView(select,-2,dp(48));
        }
        settings=button("Settings",v->{
            if(!resumed||opening||isFinishing())return;
            opening=true;
            launch(new Intent(Settings.ACTION_SETTINGS));
        });
        settings.setContentDescription("Android settings");
        back=button("Back",v->onBackPressed());
        if(wide){
            cue(back,"B");
            back.setContentDescription("Back, B button");
        }
        settings.setNextFocusRightId(back.getId());
        back.setNextFocusLeftId(settings.getId());
        header.addView(settings,-2,dp(48));
        LinearLayout.LayoutParams bp=new LinearLayout.LayoutParams(-2,dp(48));
        bp.leftMargin=dp(8);
        header.addView(back,bp);
        root.addView(header,-1,-2);

        find=button("Search apps",v->openSearch());
        find.setSaveEnabled(false);
        restoreFilter(getLastNonConfigurationInstance());
        cue(find,"X");
        find.setEllipsize(TextUtils.TruncateAt.END);
        LinearLayout.LayoutParams fp=new LinearLayout.LayoutParams(-1,dp(48));
        fp.setMargins(dp(14),dp(2),dp(14),dp(2));
        root.addView(find,fp);

        grid=new GridView(this);
        grid.setMotionEventSplittingEnabled(false);
        grid.setId(View.generateViewId());
        grid.setNextFocusUpId(find.getId());
        find.setNextFocusUpId(settings.getId());
        find.setNextFocusDownId(grid.getId());
        settings.setNextFocusDownId(find.getId());
        back.setNextFocusDownId(find.getId());
        grid.setPadding(dp(14),dp(6),dp(14),dp(12));
        grid.setHorizontalSpacing(dp(10));
        grid.setVerticalSpacing(dp(10));
        grid.setStretchMode(GridView.STRETCH_COLUMN_WIDTH);
        grid.setNumColumns(GridView.AUTO_FIT);
        grid.setColumnWidth(dp(110));
        grid.setSelector(android.R.color.transparent);
        grid.setVerticalScrollBarEnabled(true);
        grid.setAdapter(tiles);
        // Tiles own taps and accessible clicks. GridView still owns scrolling.
        slop=ViewConfiguration.get(this).getScaledTouchSlop();
        grid.setOnItemSelectedListener(new AdapterView.OnItemSelectedListener(){
            public void onNothingSelected(AdapterView<?> parent){}
            public void onItemSelected(AdapterView<?> parent,View view,int index,long id){
                if(!grid.hasFocus()||grid.isInTouchMode()||index<0||index>=entries.size())return;
                restored=entries.get(index).component;
                restore=index;
            }
        });
        grid.setOnFocusChangeListener((v,focused)->{
            if (focused) statusLine();
            int active=grid.getSelectedItemPosition()-grid.getFirstVisiblePosition();
            for(int i=0;i<grid.getChildCount();i++)grid.getChildAt(i).setSelected(focused&&i==active);
        });
        grid.addOnLayoutChangeListener((v,l,t,r,b,ol,ot,or,ob)->{
            // A late icon can request layout without changing any touch bounds.
            if(l!=ol || t!=ot || r!=or || b!=ob) nextFrame();
            if (r-l!=or-ol || b-t!=ob-ot) pageFrom = -1;
            int height=b-t;
            if(height<=0||height==ob-ot)return;
            int rows=Math.max(1,Math.round((height-dp(8))/(float)dp(134)));
            int next=Math.max(dp(98),Math.min(dp(150),(height-dp(8))/rows-dp(10)));
            if(next==tileHeight)return;
            tileHeight=next;
            iconSize=Math.min(dp(74),next-dp(54));
            cache.evictAll();
            grid.post(()->{
                if (isDestroyed()) return;
                tiles.notifyDataSetChanged();
                nextFrame();
            });
        });
        tileHeight=dp(116);
        iconSize=dp(62);
        root.addView(grid,new LinearLayout.LayoutParams(-1,0,1));
        setContentView(root);
    }
    @Override protected void onSaveInstanceState(Bundle out){
        out.putInt("position",position());
        out.putParcelable("component",selectedComponent());
        super.onSaveInstanceState(out);
    }
    private int locate(ComponentName name,int fallback){
        if(name!=null)for(int i=0;i<entries.size();i++)
            if(name.equals(entries.get(i).component))return i;
        return fallback;
    }
    private ComponentName selectedComponent(){
        if(touched!=null)return touched;
        // Touch mode can show a whole row without a cursor. Keep the app we
        // returned from until the user scrolls it off screen.
        if (grid.getSelectedItemPosition() < 0 && restored != null) {
            int at = locate(restored, -1);
            if (at >= 0 && at >= grid.getFirstVisiblePosition() && at <= grid.getLastVisiblePosition()) {
                return restored;
            }
        }
        int index=position();
        return index<entries.size()?entries.get(index).component:restored;
    }
    private int position(){
        int index=grid.getSelectedItemPosition();
        return index>=0?index:Math.max(0,grid.getFirstVisiblePosition());
    }
    @Override protected void onResume(){
        super.onResume();
        DisplayPace.prefer(getWindow());
        resumed=true;
        focusedAt=hasWindowFocus()?SystemClock.uptimeMillis():-1;
        catalogPending=true;
        tap.invalidate();
        opening=false;
        int request=++epoch;
        catalog.execute(()->{
            if(request!=epoch)return;
            List<PocketApps.Entry> found;
            try{found=apps.list();}catch(RuntimeException unavailable){found=null;}
            final List<PocketApps.Entry> result=found;
            runOnUiThread(()->{
                if(!active(request))return;
                publishApps(result);
            });
        });
    }

    private void publishApps(List<PocketApps.Entry> result) {
        pageFrom = -1;
        boolean first = entries.isEmpty();
        int previous = first ? restore : position();
        ComponentName anchor = selectedComponent();
        loaded = true;
        unavailable = result == null;
        all = unavailable ? Collections.emptyList() : result;
        entries = matching(query);
        if (editor != null) editor.recount();
        int match = locate(anchor, -1);
        boolean missing = anchor != null && match < 0;
        touched = null;
        cache.evictAll();
        tiles.notifyDataSetChanged();
        catalogPending = false;
        nextFrame();
        statusLine();

        // Old coordinates are useful for scrolling, never for choosing a replacement.
        // Move A to Search if the returning app left the filtered catalogue.
        if (missing || (entries.isEmpty() && !query.isEmpty())) {
            if (!back.hasFocus() && (!settings.hasFocus() || (first && !headerUsed))) {
                find.requestFocusFromTouch();
            }
            if (missing && !unavailable && !entries.isEmpty()) status.setText("Choose another app");
        } else if (entries.isEmpty()) {
            if (!back.hasFocus()) settings.requestFocus();
        } else if (first && !headerUsed) {
            grid.requestFocus();
        }
        if (entries.isEmpty()) {
            restored = anchor;
            restore = previous;
            return;
        }
        restore = match >= 0 ? match : Math.min(previous, entries.size() - 1);
        restored = entries.get(restore).component;
        grid.setSelection(restore);
    }

    private boolean active(int request){return request==epoch&&!isFinishing()&&!isDestroyed();}
    private List<PocketApps.Entry> matching(String value){
        PocketQuery query = new PocketQuery(value);
        if (query.empty()) return all;
        List<PocketApps.Entry> found = new java.util.ArrayList<>();
        scanMatches(query, found);
        return found;
    }
    private int scanMatches(PocketQuery query, List<PocketApps.Entry> results) {
        if (query.empty() && results == null) return all.size();
        int count = 0;
        for (PocketApps.Entry app : all) {
            if (!query.matches(app.terms)) continue;
            if (results != null) results.add(app);
            count++;
        }
        return count;
    }
    private void statusLine(){
        String message = unavailable?"Apps unavailable":!loaded?"Finding apps…":
            !query.isEmpty()?entries.size()+" of "+all.size()+" apps":entries.isEmpty()?"No apps found":
            entries.size()==1?"1 installed app":entries.size()+" installed apps";
        if (grid.getNumColumns() > 0 && entries.size() > pageRows() * grid.getNumColumns()) {
            message += "    L/R Page";
        }
        status.setText(message);
    }
    private void applyQuery(String value) {
        pageFrom = -1;
        if (isFinishing() || isDestroyed()) return;
        ComponentName anchor = selectedComponent();
        if (query.isEmpty() && !value.isEmpty()) beforeSearch = anchor;
        if (value.isEmpty()) {
            if (anchor == null) anchor = beforeSearch;
            beforeSearch = null;
        }
        query = value;
        showFilter();
        entries = matching(query);
        int match = locate(anchor, -1);
        boolean gone = query.isEmpty() && anchor != null && match < 0;
        touched = null;
        restore = Math.max(0, match);
        restored = entries.isEmpty() ? anchor : entries.get(restore).component;
        tiles.notifyDataSetChanged();
        nextFrame();
        statusLine();
        if (!loaded) headerUsed = false;
        if (entries.isEmpty() || gone) find.requestFocusFromTouch();
        else grid.requestFocusFromTouch();
        if (!entries.isEmpty()) grid.setSelection(restore);
    }

    private void showFilter() {
        boolean active = !query.isEmpty();
        find.setText(active ? "Search  ·  " + query : "Search apps");
        back.setText(active ? "Clear" : "Back");
        back.setContentDescription(active ? "Clear app search, B button" : "Back, B button");
    }

    @Override public void onBackPressed() {
        if (query.isEmpty()) finish();
        else applyQuery("");
    }

    // Process-local only. Do not put typed text in saved state or preferences.
    private static final class Filter {
        final String text;
        final ComponentName previous;
        Filter(String text, ComponentName previous) {
            this.text = text;
            this.previous = previous;
        }
    }

    @Override public Object onRetainNonConfigurationInstance() {
        return query.isEmpty() ? null : new Filter(query, beforeSearch);
    }

    private void restoreFilter(Object last) {
        if (!(last instanceof Filter)) return;
        Filter filter = (Filter) last;
        query = filter.text;
        beforeSearch = filter.previous;
        showFilter();
    }

    private void openSearch(){
        if(!resumed||opening||editor!=null||isFinishing())return;
        navigator.reset();
        editor=new PocketSearch(this,"App name or package",query,
            value -> loaded ? scanMatches(new PocketQuery(value), null) : -1,this::applyQuery);
        editor.setOnDismissListener(dialog->{if(editor==dialog)editor=null;});
        editor.show();
    }
    @Override protected void onPause(){
        navigator.reset();
        touching=false;
        resumed=false;
        focusedAt=-1;
        tap.invalidate();
        if(editor!=null)editor.dismiss();
        epoch++;
        super.onPause();
    }
    @Override protected void onDestroy(){
        catalog.shutdownNow();
        icons.shutdownNow();
        cache.evictAll();
        super.onDestroy();
    }
    private void open(int index){
        if(!resumed||opening||isFinishing()||index<0||index>=entries.size()||
            !tap.ready()||!hasWindowFocus()||editor!=null||grid.isLayoutRequested())return;
        int version=tap.generation();
        opening=true;
        PocketApps.Entry entry=entries.get(index);
        touched=entry.component;
        int request=epoch;
        catalog.execute(()->{
            if(request!=epoch)return;
            Intent target;
            try{target=apps.resolve(entry);}catch(RuntimeException unavailable){target=null;}
            final Intent verified=target;
            runOnUiThread(()->{
                if(!active(request))return;
                if(!resumed || !hasWindowFocus() || version!=tap.generation() ||
                        index>=entries.size() || entries.get(index)!=entry){
                    opening=false;
                    touched=null;
                    return;
                }
                launch(verified);
            });
        });
    }
    private void launch(Intent target){
        if(target!=null)try{startActivity(target);return;}catch(RuntimeException unavailable){ /* Removed or denied. */ }
        opening=false;
        touched=null;
        Toast.makeText(this,"Unable to open this app.",Toast.LENGTH_SHORT).show();
    }
    private boolean navigating() {
        return resumed && !opening && !touching && editor==null && focusedAt>=0 &&
                hasWindowFocus() && !isFinishing() && !isDestroyed();
    }

    @Override public boolean dispatchTouchEvent(MotionEvent event) {
        int action=event.getActionMasked();
        if(action==MotionEvent.ACTION_DOWN){
            navigator.reset();
            pageFrom = -1;
            touching=true;
        }else if(action==MotionEvent.ACTION_UP || action==MotionEvent.ACTION_CANCEL){
            touching=false;
        }
        return super.dispatchTouchEvent(event);
    }

    @Override public boolean dispatchGenericMotionEvent(MotionEvent e) {
        return navigator.motion(e,focusedAt) || super.dispatchGenericMotionEvent(e);
    }

    // Match GridView's actual column count, including a short final row after filtering.
    private void move(int code) {
        pageFrom = -1;
        if(entries.isEmpty())headerUsed=true;
        if(getCurrentFocus()==null){
            if(entries.isEmpty())settings.requestFocusFromTouch();
            else focusGrid();
            return;
        }
        boolean up=code==KeyEvent.KEYCODE_DPAD_UP;
        boolean down=code==KeyEvent.KEYCODE_DPAD_DOWN;
        boolean left=(code==KeyEvent.KEYCODE_DPAD_LEFT) ^ (grid.getLayoutDirection()==View.LAYOUT_DIRECTION_RTL);
        if(settings.hasFocus() || back.hasFocus()){
            if(down)find.requestFocusFromTouch();
            else if(!up)(left?settings:back).requestFocusFromTouch();
        }else if(find.hasFocus()){
            if(up)settings.requestFocusFromTouch();
            else if(down&&!entries.isEmpty())focusGrid();
        }else if(grid.hasFocus()&&!entries.isEmpty()){
            if(grid.isInTouchMode()||grid.getSelectedItemPosition()<0){
                focusGrid();
                return;
            }
            int pos=grid.getSelectedItemPosition(), count=entries.size();
            int columns=Math.max(1,grid.getNumColumns());
            int row=pos-pos%columns;
            if(up&&row==0){
                find.requestFocusFromTouch();
                return;
            }
            int next=pos;
            if(up)next-=columns;
            else if(down&&row+columns<count)next=Math.min(count-1,pos+columns);
            else if(!down&&left&&pos>row)next--;
            else if(!down&&!left&&pos+1<Math.min(count,row+columns))next++;
            if(pos!=next)grid.setSelection(next);
        }
    }

    @Override public boolean dispatchKeyEvent(KeyEvent event){
        int code=event.getKeyCode();
        if(entries.isEmpty()&&event.getAction()==KeyEvent.ACTION_DOWN)headerUsed=true;
        if(code==KeyEvent.KEYCODE_BUTTON_X){
            if(event.getAction()==KeyEvent.ACTION_DOWN&&event.getRepeatCount()==0)openSearch();
            return true;
        }
        if (drawerKey(event)) return true;
        if(code==KeyEvent.KEYCODE_BUTTON_A || code==KeyEvent.KEYCODE_DPAD_CENTER ||
                code==KeyEvent.KEYCODE_ENTER || code==KeyEvent.KEYCODE_NUMPAD_ENTER){
            if(event.getAction()==KeyEvent.ACTION_DOWN&&event.getRepeatCount()==0){
                if(!freshKey(event))return true;
                if(find.hasFocus())find.performClick();
                else if(settings.hasFocus())settings.performClick();
                else if(back.hasFocus())back.performClick();
                else if(entries.isEmpty())settings.requestFocusFromTouch();
                else if(grid.hasFocus()&&!grid.isInTouchMode()&&grid.getSelectedItemPosition()>=0)
                    confirmGrid(event,grid.getSelectedItemPosition());
                else focusGrid();
            }
            return true;
        }
        return navigator.key(event,focusedAt) || super.dispatchKeyEvent(event);
    }

    private boolean drawerKey(KeyEvent event) {
        int code = event.getKeyCode();
        if (code != KeyEvent.KEYCODE_BUTTON_B && code != KeyEvent.KEYCODE_BUTTON_L1
                && code != KeyEvent.KEYCODE_BUTTON_R1) return false;
        if (event.getAction() != KeyEvent.ACTION_DOWN || event.getRepeatCount() != 0
                || event.isCanceled() || !freshKey(event)) return true;
        navigator.reset();
        if (code == KeyEvent.KEYCODE_BUTTON_B) onBackPressed();
        else if (navigating() && !catalogPending && !entries.isEmpty() && !grid.isLayoutRequested()) {
            page(code == KeyEvent.KEYCODE_BUTTON_L1 ? -1 : 1);
        }
        return true;
    }

    private int pageRows() {
        int height = grid.getHeight() - grid.getPaddingTop() - grid.getPaddingBottom();
        int gap = grid.getVerticalSpacing();
        return Math.max(1, (height + gap) / Math.max(1, tileHeight + gap));
    }

    private void page(int direction) {
        int cols = grid.getNumColumns();
        int last = entries.size() - 1;
        if (cols <= 0 || last < 0) return;
        int from = locate(selectedComponent(), 0);
        int row = Math.max(0, Math.min(last / cols, from / cols + direction * pageRows()));
        int to = Math.min(last, row * cols + from % cols);
        // An immediate reversal should recover even a column missing on the last row.
        if (pageFrom >= 0 && from == pageTo && Integer.compare(pageFrom, from) == direction) {
            to = pageFrom;
        }
        if (from != to) {
            pageFrom = from;
            pageTo = to;
        }
        grid.requestFocusFromTouch();
        grid.setSelection(to);
    }

    private void focusGrid(){
        int index=locate(touched,locate(restored,position()));
        if(index<grid.getFirstVisiblePosition()||index>grid.getLastVisiblePosition())index=position();
        grid.requestFocusFromTouch();
        grid.setSelection(Math.min(index,entries.size()-1));
    }

    private void confirmGrid(KeyEvent event,int index){
        if(tap.fresh(event.getDownTime(),SystemClock.uptimeMillis(),ViewConfiguration.getLongPressTimeout()))
            open(index);
    }

    private final class AppIcon extends View {
        private final Rect slot=new Rect();
        private final Paint filter=new Paint(Paint.FILTER_BITMAP_FLAG);
        private Bitmap image;

        AppIcon(){ super(PocketActivity.this); }

        void show(Bitmap bitmap){
            image=bitmap;
            invalidate();
        }

        @Override protected void onDraw(Canvas canvas){
            if(image==null)return;
            slot.set(0,0,getWidth(),getHeight());
            canvas.drawBitmap(image,null,slot,filter);
        }
    }

    private final class Tile extends LinearLayout {
        ComponentName component;
        @Override public void setSelected(boolean selected){
            super.setSelected(selected && grid.hasFocus() && !grid.isInTouchMode());
        }
        final AppIcon icon;
        final TextView label;
        Future<?> task;
        int token;
        Tile(){
            super(PocketActivity.this);
            setOnClickListener(v->{
                int index=grid.getPositionForView(this);
                if(index>=0 && index<entries.size() && entries.get(index).component.equals(component))
                    open(index);
            });
            setFocusable(false);
            setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_YES);
            setOrientation(VERTICAL);
            setGravity(Gravity.CENTER);
            setBackground(PocketStyle.tile(getContext()));
            setPadding(dp(8),dp(8),dp(8),dp(8));
            icon=new AppIcon();
            icon.setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
            addView(icon,iconSize,iconSize);
            label=text("",14);
            label.setGravity(Gravity.CENTER);
            label.setMaxLines(2);
            label.setIncludeFontPadding(false);
            label.setAutoSizeTextTypeUniformWithConfiguration(10,15,1,TypedValue.COMPLEX_UNIT_SP);
            addView(label,-1,dp(37));
        }
        private void cancelTap(){
            tap.cancel(this);
            setPressed(false);
        }

        @Override protected void onDetachedFromWindow(){
            cancelTap();
            super.onDetachedFromWindow();
        }

        @Override protected void onLayout(boolean changed,int left,int top,int right,int bottom){
            if(changed) cancelTap();
            super.onLayout(changed,left,top,right,bottom);
        }

        private boolean inside(float x,float y){
            return x>=0 && y>=0 && x<getWidth() && y<getHeight();
        }

        @Override public boolean onTouchEvent(MotionEvent event){
            int action=event.getActionMasked();
            float x=event.getX(), y=event.getY();
            if(event.getPointerCount()!=1 || (action==MotionEvent.ACTION_CANCEL) || !resumed || !hasWindowFocus() ||
                    !inside(x,y) ||
                    (event.getFlags() & (MotionEvent.FLAG_WINDOW_IS_OBSCURED |
                            MotionEvent.FLAG_WINDOW_IS_PARTIALLY_OBSCURED))!=0){
                cancelTap();
                return true;
            }
            long now=SystemClock.uptimeMillis(), start=event.getDownTime();
            int timeout=ViewConfiguration.getLongPressTimeout(), pointer=event.getPointerId(0);
            if(action==MotionEvent.ACTION_DOWN){
                setPressed(tap.press(this,token,pointer,start,now,timeout,x,y));
            }else if(action==MotionEvent.ACTION_MOVE || action==MotionEvent.ACTION_UP){
                for(int i=0;i<event.getHistorySize();i++){
                    float hx=event.getHistoricalX(i), hy=event.getHistoricalY(i);
                    if(!inside(hx,hy) || !tap.track(this,token,pointer,start,now,timeout,hx,hy,slop,false)){
                        cancelTap();
                        return true;
                    }
                }
                boolean up=action==MotionEvent.ACTION_UP;
                boolean valid=tap.track(this,token,pointer,start,now,timeout,x,y,slop,up);
                setPressed(valid && !up);
                if(valid && up)performClick();
            }else cancelTap();
            return true;
        }
        void bind(PocketApps.Entry entry){
            cancelTap();
            int current=++token, size=iconSize;
            if(task!=null)task.cancel(false);
            setLayoutParams(new AbsListView.LayoutParams(-1,tileHeight));
            label.setText(entry.title);
            setContentDescription(entry.title);
            label.setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
            icon.setLayoutParams(new LinearLayout.LayoutParams(size,size));
            Bitmap bitmap=cache.get(entry.component);
            if(bitmap!=null||!entry.component.equals(component))icon.show(bitmap);
            component=entry.component;
            if(bitmap!=null||icons.isShutdown()||!resumed)return;
            int request=epoch;
            task=icons.submit(()->{
                if(request!=epoch)return;
                Bitmap image=apps.icon(entry,Math.min(size,192));
                if(image==null)return;
                runOnUiThread(()->{
                    if(!active(request)||token!=current||iconSize!=size)return;
                    cache.put(entry.component,image);
                    icon.show(image);
                });
            });
        }
    }
    private final class Tiles extends BaseAdapter{
        public int getCount(){return entries.size();}
        public PocketApps.Entry getItem(int pos){return entries.get(pos);}
        public long getItemId(int pos){return pos;}
        public View getView(int pos,View recycled,ViewGroup parent){
            Tile tile=recycled instanceof Tile?(Tile)recycled:new Tile();
            tile.bind(getItem(pos));
            return tile;
        }
    }
}

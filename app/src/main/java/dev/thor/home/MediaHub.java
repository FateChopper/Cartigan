package dev.thor.home;

import android.app.*;
import android.content.*;
import android.database.Cursor;
import android.graphics.*;
import android.graphics.drawable.GradientDrawable;
import android.hardware.display.DisplayManager;
import android.media.AudioManager;
import android.net.Uri;
import android.os.Handler;
import android.os.Looper;
import android.provider.OpenableColumns;
import android.text.TextUtils;
import android.view.*;
import android.widget.*;
import java.util.*;
import java.util.concurrent.*;
import org.json.JSONArray;
import static android.view.ViewGroup.LayoutParams.*;

/** Device-local media shelves. Never read a file URI from a game or imported profile. */
final class MediaHub {
    private static final int PICK = 8237, LIMIT = 32;
    private static final int MINT = 0xff84f4d6, INK = 0xff112434;
    private final MainActivity host;
    private final ContentResolver resolver;
    private final SharedPreferences prefs;
    private final Handler main = new Handler(Looper.getMainLooper());
    private final ExecutorService io = Executors.newSingleThreadExecutor();
    private final List<Uri> items = new ArrayList<>();
    private final Map<Uri,String> names = new HashMap<>();
    private final List<Deck> decks = new ArrayList<>();
    private Dialog room;
    private ConsoleDialog picker;
    private Presentation panel;
    private VideoView player;
    private ImageView photo;
    private TextView center;
    private String kind, title, message;
    private int index;
    private volatile int generation;
    private boolean ready, playing, autoStart, zoom;
    boolean panelEnabled = true;

    MediaHub(MainActivity activity) {
        host = activity;
        resolver = host.getContentResolver();
        prefs = host.getSharedPreferences("media-shelves", Context.MODE_PRIVATE);
    }
    boolean active() { return room != null; }
    private boolean gallery() { return "gallery".equals(kind) || "photos".equals(kind); }
    private String name(Uri u) {
        return names.getOrDefault(u, "Item " + (items.indexOf(u) + 1));
    }
    private static int dp(Context c, int n) {
        return Math.round(n * c.getResources().getDisplayMetrics().density);
    }
    private static LinearLayout column(Context c) {
        LinearLayout box = new LinearLayout(c);
        box.setOrientation(LinearLayout.VERTICAL);
        int gap = dp(c,12);
        box.setPadding(gap,gap,gap,gap);
        box.setBackground(new GradientDrawable(GradientDrawable.Orientation.TL_BR,
                new int[]{0xff153b46,0xff102136,0xff090f21}));
        return box;
    }
    private static TextView label(Context c, String text, int size) {
        TextView t = new TextView(c);
        t.setText(text);
        t.setTextSize(size);
        t.setTextColor(Color.WHITE);
        t.setTypeface(Typeface.create("sans-serif-medium",Typeface.NORMAL));
        t.setGravity(Gravity.CENTER);
        t.setMaxLines(2);
        t.setEllipsize(TextUtils.TruncateAt.END);
        return t;
    }
    private static Button button(LinearLayout row, String text, Runnable run) {
        Context c = row.getContext();
        Button b = new Button(c);
        b.setAllCaps(false);
        b.setText(text);
        b.setSingleLine();
        b.setPadding(0,0,0,0);
        b.setAutoSizeTextTypeUniformWithConfiguration(9,15,1,android.util.TypedValue.COMPLEX_UNIT_SP);
        b.setOnClickListener(v -> run.run());
        View.OnFocusChangeListener paint = (v,focus) -> {
            GradientDrawable bg = new GradientDrawable();
            bg.setColor(focus ? MINT : 0xff26435a);
            bg.setCornerRadius(dp(c,16));
            b.setBackground(bg);
            b.setTextColor(focus ? INK : Color.WHITE);
        };
        paint.onFocusChange(b,false);
        b.setOnFocusChangeListener(paint);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(0,dp(c,48),1);
        lp.setMargins(dp(c,2),0,dp(c,2),0);
        row.addView(b,lp);
        return b;
    }

    void open(String value) {
        if (active()) return;
        kind = value;
        title = "photos".equals(kind) ? "Photos" : gallery() ? "Gallery" : "music".equals(kind) ? "Music" : "Videos";
        items.clear();
        names.clear();
        try {
            JSONArray saved = new JSONArray(prefs.getString(kind,"[]"));
            for (int i=0; i<saved.length() && i<LIMIT; i++) add(Uri.parse(saved.getString(i)));
        } catch (Exception ignored) { items.clear(); }
        room = new Dialog(host,android.R.style.Theme_Material_NoActionBar_Fullscreen);
        room.setOnDismissListener(d -> { if (d==room) dispose(true); });
        room.setOnKeyListener((d,code,event) -> {
            if (event.getAction()!=KeyEvent.ACTION_DOWN || event.getRepeatCount()>0) return false;
            switch(code) {
                case KeyEvent.KEYCODE_BUTTON_B: room.dismiss(); break;
                case KeyEvent.KEYCODE_BUTTON_L1: step(-1); break;
                case KeyEvent.KEYCODE_BUTTON_R1: step(1); break;
                case KeyEvent.KEYCODE_BUTTON_X: pick(); break;
                case KeyEvent.KEYCODE_BUTTON_Y: switchPanel(); break;
                case KeyEvent.KEYCODE_MEDIA_PLAY_PAUSE: toggle(); break;
                default: return false;
            }
            return true;
        });
        Context c = room.getContext();
        LinearLayout root = column(c);
        FrameLayout stage = new FrameLayout(c);
        root.addView(stage,new LinearLayout.LayoutParams(MATCH_PARENT,0,1));
        photo = new ImageView(c);
        photo.setScaleType(ImageView.ScaleType.FIT_CENTER);
        stage.addView(photo,MATCH_PARENT,MATCH_PARENT);
        center = label(c,"",24);
        stage.addView(center,MATCH_PARENT,MATCH_PARENT);
        if (!gallery()) {
            player = new VideoView(c);
            player.setAudioFocusRequest(AudioManager.AUDIOFOCUS_GAIN);
            player.setFocusable(false);
            boolean music = "music".equals(kind);
            stage.addView(player,0,new FrameLayout.LayoutParams(music?1:MATCH_PARENT,
                    music?1:MATCH_PARENT,Gravity.CENTER));
        }
        decks.add(new Deck(root,false));
        room.setContentView(root);
        room.show();
        if (panelEnabled) showPanel();
        select(Math.max(0,Math.min(items.size()-1,prefs.getInt(kind+".position",0))),false);
        resolveNames();
    }

    private void switchPanel() {
        if (panel!=null && panel.isShowing()) {
            panel.dismiss();
            panel=null;
            toast("Lower screen released");
        } else if (panelEnabled) {
            showPanel();
            if (panel==null || !panel.isShowing()) toast("Lower screen unavailable");
        } else toast("Enable the lower screen in display settings");
    }

    private void showPanel() {
        int own = host.getWindowManager().getDefaultDisplay().getDisplayId();
        for (Display screen : host.getSystemService(DisplayManager.class).getDisplays()) {
            Display.Mode m = screen.getMode();
            if (!screen.isValid() || screen.getDisplayId()==own || screen.getDisplayId()==Display.DEFAULT_DISPLAY
                    || screen.getState()==Display.STATE_OFF || (screen.getFlags()&Display.FLAG_PRIVATE)!=0
                    || Math.max(m.getPhysicalWidth(),m.getPhysicalHeight())!=1240
                    || Math.min(m.getPhysicalWidth(),m.getPhysicalHeight())!=1080) continue;
            try {
                Presentation p = new Presentation(host,screen);
                p.getWindow().addFlags(WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE);
                LinearLayout root = column(p.getContext());
                Deck controls = new Deck(root,true);
                p.setContentView(root);
                p.setOnDismissListener(d -> {
                    decks.remove(controls);
                    if (panel==d) panel=null;
                });
                p.show();
                panel = p;
                decks.add(controls);
            } catch (RuntimeException unavailable) { /* Main controls remain available. */ }
            return;
        }
    }

    private final class Deck {
        final TextView heading;
        final SeekBar seek;
        final Button action;
        final LinearLayout queue;
        Deck(LinearLayout root, boolean secondary) {
            Context c = root.getContext();
            heading = label(c,"",secondary?18:14);
            heading.setTextColor(MINT);
            root.addView(heading,MATCH_PARENT,dp(c,secondary?62:42));
            if (secondary) {
                ScrollView list = new ScrollView(c);
                queue = new LinearLayout(c);
                queue.setOrientation(LinearLayout.VERTICAL);
                list.addView(queue);
                root.addView(list,new LinearLayout.LayoutParams(MATCH_PARENT,0,1));
            } else queue = null;
            seek = new SeekBar(c);
            if (!gallery()) {
                seek.setContentDescription("Playback position");
                seek.setProgressTintList(android.content.res.ColorStateList.valueOf(MINT));
                seek.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener(){
                    public void onProgressChanged(SeekBar s,int n,boolean user) {}
                    public void onStartTrackingTouch(SeekBar s) {}
                    public void onStopTrackingTouch(SeekBar s) {
                        if (ready) player.seekTo(s.getProgress());
                    }
                });
                root.addView(seek,MATCH_PARENT,dp(c,32));
            }
            LinearLayout row = new LinearLayout(c);
            root.addView(row,MATCH_PARENT,WRAP_CONTENT);
            button(row,"Back",()->room.dismiss());
            button(row,"Add",MediaHub.this::pick);
            button(row,"Previous",()->step(-1));
            action = button(row,"Play",MediaHub.this::toggle);
            button(row,"Next",()->step(1));
            button(row,"Library",MediaHub.this::library);
            if (secondary) button(row,"Release",MediaHub.this::switchPanel);
        }
        void rebuild() {
            if (queue==null) return;
            queue.removeAllViews();
            for (int i=0; i<items.size(); i++) {
                int n=i;
                LinearLayout row = new LinearLayout(queue.getContext());
                queue.addView(row,MATCH_PARENT,WRAP_CONTENT);
                button(row,(n==index?"●  ":"") + name(items.get(n)),()->select(n,true));
            }
        }
    }

    private void add(Uri u) {
        if (u!=null && "content".equals(u.getScheme()) && items.size()<LIMIT && !items.contains(u))
            items.add(u);
    }
    private void pick() {
        Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
                .setType(gallery()?"image/*":"music".equals(kind)?"audio/*":"video/*")
                .putExtra(Intent.EXTRA_ALLOW_MULTIPLE,true)
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION);
        try { host.startActivityForResult(i,PICK); }
        catch (ActivityNotFoundException missing) { toast("No file picker available"); }
    }
    boolean result(int request,int result,Intent data) {
        if (request!=PICK) return false;
        if (!active() || result!=Activity.RESULT_OK || data==null) return true;
        int first=items.size();
        ClipData clips=data.getClipData();
        int count=clips==null?1:clips.getItemCount();
        boolean temporary=false;
        for (int i=0; i<count; i++) {
            Uri u=clips==null?data.getData():clips.getItemAt(i).getUri();
            if (items.size()>=LIMIT && !items.contains(u)) { toast("32 items per shelf. Remove an item in Library."); break; }
            add(u);
            if (!items.contains(u)) continue;
            try { resolver.takePersistableUriPermission(u,Intent.FLAG_GRANT_READ_URI_PERMISSION); }
            catch (SecurityException denied) { temporary=true; }
        }
        if (temporary) toast("Some files may require access again after restart");
        save();
        select(items.size()>first?first:index,true);
        resolveNames();
        return true;
    }
    private void toast(String text) { Toast.makeText(host,text,Toast.LENGTH_LONG).show(); }
    private void save() {
        JSONArray a=new JSONArray();
        for (Uri u:items) a.put(u.toString());
        prefs.edit().putString(kind,a.toString()).apply();
    }
    private void resolveNames() {
        Dialog owner=room;
        List<Uri> snapshot=new ArrayList<>(items);
        io.execute(()->{
            Map<Uri,String> found=new HashMap<>();
            for (Uri u:snapshot) {
                try (Cursor cursor=resolver.query(u,new String[]{OpenableColumns.DISPLAY_NAME},null,null,null)) {
                    if (cursor!=null && cursor.moveToFirst() && !cursor.isNull(0)) found.put(u,cursor.getString(0));
                } catch (RuntimeException ignored) {}
            }
            main.post(()->{
                if (owner!=room) return;
                names.putAll(found);
                refresh();
            });
        });
    }
    private void library() {
        if (items.isEmpty()) { pick(); return; }
        if (picker!=null && picker.isShowing()) return;
        String[] choices=new String[items.size()];
        for (int i=0;i<choices.length;i++) choices[i]=name(items.get(i));
        picker=new ConsoleDialog.Builder(host)
                .setTitle(title+"  ·  "+items.size()+" / "+LIMIT)
                .setItems(choices,(d,n)->select(n,true))
                .setNegativeButton("Lower screen",(d,n)->switchPanel())
                .setNeutralButton("Remove current from shelf",(d,n)->{
                    Uri u=items.remove(index);
                    save();
                    boolean shared=false;
                    for (String other : new String[]{"gallery","photos","music","video"}) {
                        if (other.equals(kind)) continue;
                        try {
                            JSONArray saved=new JSONArray(prefs.getString(other,"[]"));
                            for (int i=0;i<saved.length();i++) shared |= u.toString().equals(saved.getString(i));
                        } catch (org.json.JSONException ignored) { shared=true; }
                    }
                    if (!shared) {
                        try { resolver.releasePersistableUriPermission(u,Intent.FLAG_GRANT_READ_URI_PERMISSION); }
                        catch (SecurityException ignored) {}
                    }
                    select(Math.max(0,Math.min(index,items.size()-1)),false);
                }).show();
    }

    private void step(int direction) {
        if (!items.isEmpty()) select(Math.floorMod(index+direction,items.size()),true);
    }
    private void select(int n, boolean play) {
        int token=++generation;
        main.removeCallbacks(tick);
        if (player!=null) player.stopPlayback();
        ready=playing=zoom=false;
        autoStart=play;
        index=n;
        prefs.edit().putInt(kind+".position",index).apply();
        photo.setImageDrawable(null);
        photo.setScaleType(ImageView.ScaleType.FIT_CENTER);
        message=items.isEmpty()?"Add files to your shelf":"Opening…";
        refresh();
        if (items.isEmpty()) return;
        Uri u=items.get(n);
        if (gallery()) {
            io.execute(()->{
                if (token!=generation) return;
                try {
                    Bitmap b=ImageDecoder.decodeBitmap(ImageDecoder.createSource(resolver,u),(decoder,info,source)->{
                        int side=Math.max(info.getSize().getWidth(),info.getSize().getHeight());
                        if (side>2048) decoder.setTargetSampleSize((side+2047)/2048);
                    });
                    main.post(()->{
                        if (token!=generation) return;
                        photo.setImageBitmap(b);
                        ready=true;
                        message="";
                        refresh();
                    });
                } catch (Exception bad) { main.post(()->failure(token)); }
            });
        } else {
            player.setOnPreparedListener(mp->{
                if (token!=generation) return;
                ready=true;
                message="";
                if (autoStart) toggle();
                else refresh();
            });
            player.setOnErrorListener((mp,what,extra)->{ failure(token); return true; });
            player.setOnCompletionListener(mp->{
                if (token!=generation) return;
                if (index+1<items.size()) step(1);
                else {
                    playing=false;
                    main.removeCallbacks(tick);
                    player.seekTo(0);
                    refresh();
                }
            });
            try { player.setVideoURI(u); }
            catch (RuntimeException unavailable) { failure(token); }
        }
    }
    private void failure(int token) {
        if (token!=generation) return;
        ready=playing=false;
        main.removeCallbacks(tick);
        message="Cannot open this file. Check access or format.";
        refresh();
    }
    private void toggle() {
        if (items.isEmpty()) { pick(); return; }
        if (!ready) { select(index,true); return; }
        if (gallery()) {
            zoom=!zoom;
            photo.setScaleType(zoom?ImageView.ScaleType.CENTER_CROP:ImageView.ScaleType.FIT_CENTER);
        } else if (playing) { pause(); return; }
        else {
            player.start();
            playing=true;
            main.removeCallbacks(tick);
            main.postDelayed(tick,1000);
        }
        refresh();
    }
    private static String time(int ms) {
        int seconds=Math.max(0,ms)/1000;
        return String.format(Locale.ROOT,"%d:%02d",seconds/60,seconds%60);
    }
    private final Runnable tick=new Runnable(){
        @Override public void run(){
            if (!active() || !playing) return;
            progress();
            main.postDelayed(this,1000);
        }
    };
    private void progress() {
        String line="CARTIGAN   /   "+title;
        if (!items.isEmpty()) line+="    "+(index+1)+" of "+items.size()+"    ·    "+name(items.get(index));
        int at=0, end=0;
        if (ready && player!=null) {
            at=player.getCurrentPosition();
            end=player.getDuration();
            line+="    "+time(at)+" / "+time(end);
        }
        for (Deck d:decks) {
            d.heading.setText(line);
            d.seek.setEnabled(end>0);
            if (!d.seek.isPressed()) {
                d.seek.setMax(Math.max(1,end));
                d.seek.setProgress(at);
            }
        }
    }
    private void refresh() {
        progress();
        String text=message;
        if (ready && "music".equals(kind)) text="♫\n"+name(items.get(index));
        center.setText(text);
        for (Deck d:decks) {
            d.action.setText(items.isEmpty()?"Choose":!ready?"Retry":gallery()?(zoom?"Fit":"Fill"):(playing?"Pause":"Play"));
            d.rebuild();
        }
    }
    void pause() {
        autoStart=false;
        main.removeCallbacks(tick);
        if (playing) {
            playing=false;
            player.pause();
            refresh();
        }
    }
    private void dispose(boolean notify) {
        generation++;
        main.removeCallbacksAndMessages(null);
        ready=playing=autoStart=false;
        if (player!=null) player.stopPlayback();
        if (picker!=null) picker.dismiss();
        picker=null;
        if (panel!=null) panel.dismiss();
        decks.clear();
        player=null;
        panel=null;
        room=null;
        photo=null;
        center=null;
        if (notify) host.mediaClosed();
    }
    void close() {
        if (room!=null) {
            room.setOnDismissListener(null);
            room.dismiss();
            dispose(false);
        }
        io.shutdownNow();
    }
}

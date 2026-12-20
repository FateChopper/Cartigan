package dev.thor.home;

import android.app.Activity;
import android.app.ActivityManager;
import android.app.ActivityOptions;
import android.content.Intent;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.hardware.display.DisplayManager;
import android.media.AudioManager;
import android.os.Bundle;
import android.os.SystemClock;
import android.view.Display;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;

import java.lang.ref.WeakReference;

import static android.view.ViewGroup.LayoutParams.MATCH_PARENT;
import static android.view.ViewGroup.LayoutParams.WRAP_CONTENT;

/** A separate task keeps transport controls available while another app owns the main screen. */
public final class RemoteActivity extends Activity {
    private static WeakReference<RemoteActivity> current = new WeakReference<>(null);
    private static int session;

    /** Main thread only. Invalidates late launches as well as closing the visible remote. */
    static void stop() {
        ++session;
        RemoteActivity remote = current.get();
        current.clear();
        if (remote != null && !remote.isFinishing()) remote.finishAndRemoveTask();
    }

    private static int lowerScreen(Activity host) {
        int own = host.getWindowManager().getDefaultDisplay().getDisplayId();
        for (Display display : host.getSystemService(DisplayManager.class).getDisplays()) {
            int id = display.getDisplayId();
            if (id == own || id == Display.DEFAULT_DISPLAY || !display.isValid()
                    || display.getState() == Display.STATE_OFF
                    || (display.getFlags() & Display.FLAG_PRIVATE) != 0) continue;
            Display.Mode mode = display.getMode();
            int w = mode.getPhysicalWidth(), h = mode.getPhysicalHeight();
            if (Math.max(w,h) == 1240 && Math.min(w,h) == 1080) return id;
        }
        return -1;
    }

    private static boolean openRemote(Activity host, String app) {
        try {
            int id = lowerScreen(host);
            if (id < 0) return false;
            Intent controls = new Intent(host, RemoteActivity.class)
                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_CLEAR_TASK)
                    .putExtra("session",session).putExtra("display",id).putExtra("app",app);
            if (!host.getSystemService(ActivityManager.class).isActivityStartAllowedOnDisplay(host,id,controls)) return false;
            host.startActivity(controls,ActivityOptions.makeBasic().setLaunchDisplayId(id).toBundle());
            return true;
        } catch (RuntimeException denied) {
            return false; // The display may have disappeared or the firmware may deny placement.
        }
    }

    static boolean play(Activity host, String pkg, boolean panelEnabled) {
        stop();
        if (pkg == null || pkg.isEmpty() || pkg.equals(host.getPackageName())) return false;
        try {
            Intent player = host.getPackageManager().getLaunchIntentForPackage(pkg);
            if (player == null) {
                Toast.makeText(host,"Player unavailable. Check your installed apps.",Toast.LENGTH_LONG).show();
                return false;
            }
            if (panelEnabled && !openRemote(host,pkg)) {
                Toast.makeText(host,"Lower display unavailable. Opening player only.",Toast.LENGTH_SHORT).show();
            }
            // Launch from the original activity so Android uses the original display by default.
            host.startActivity(player);
            return true;
        } catch (RuntimeException denied) {
            stop();
            Toast.makeText(host,"Android could not open this player.",Toast.LENGTH_LONG).show();
            return false;
        }
    }

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        DisplayPace.prefer(getWindow());
        Intent launch = getIntent();
        if (launch.getIntExtra("session",-1) != session ||
                launch.getIntExtra("display",-1) != getWindowManager().getDefaultDisplay().getDisplayId()) {
            finishAndRemoveTask();
            return;
        }
        current = new WeakReference<>(this);
        String pkg = launch.getStringExtra("app");
        String label = "com.google.android.youtube".equals(pkg) ? "YouTube" :
                pkg != null && pkg.contains("nuvio") ? "Nuvio" : "Media";
        ScrollView scroll = new ScrollView(this);
        scroll.setFillViewport(true);
        LinearLayout deck = new LinearLayout(this);
        deck.setOrientation(LinearLayout.VERTICAL);
        deck.setGravity(Gravity.CENTER);
        deck.setPadding(dp(20),dp(12),dp(20),dp(12));
        deck.setBackground(new GradientDrawable(GradientDrawable.Orientation.TL_BR,
                new int[]{0xff153b46,0xff102136,0xff090f21}));
        scroll.addView(deck,MATCH_PARENT,WRAP_CONTENT);
        heading(deck,"C A R T I G A N    /    R E M O T E",12,0xff84f4d6);
        heading(deck,label,27,0xffffffff);
        heading(deck,"Start playback above. Controls go to Android’s active player. Some apps ignore skip commands.",14,0xffc2dae8);
        action(deck,"Play / pause",() -> mediaKey(KeyEvent.KEYCODE_MEDIA_PLAY_PAUSE));
        LinearLayout row = new LinearLayout(this);
        deck.addView(row,MATCH_PARENT,WRAP_CONTENT);
        action(row,"Previous",() -> mediaKey(KeyEvent.KEYCODE_MEDIA_PREVIOUS));
        action(row,"Next",() -> mediaKey(KeyEvent.KEYCODE_MEDIA_NEXT));
        action(deck,"Close remote",this::finishAndRemoveTask);
        setContentView(scroll);
    }

    private void mediaKey(int code) {
        AudioManager audio = getSystemService(AudioManager.class);
        long time = SystemClock.uptimeMillis();
        try {
            audio.dispatchMediaKeyEvent(new KeyEvent(time,time,KeyEvent.ACTION_DOWN,code,0));
            audio.dispatchMediaKeyEvent(new KeyEvent(time,SystemClock.uptimeMillis(),KeyEvent.ACTION_UP,code,0));
        } catch (RuntimeException denied) {
            Toast.makeText(this,"Media controls unavailable.",Toast.LENGTH_SHORT).show();
        }
    }

    private int dp(int value) {
        return Math.round(value * getResources().getDisplayMetrics().density);
    }

    private void heading(LinearLayout deck, String text, int size, int color) {
        TextView view = new TextView(this);
        view.setText(text);
        view.setTextSize(size);
        view.setTextColor(color);
        view.setTypeface(Typeface.create("sans-serif-medium",Typeface.NORMAL));
        view.setGravity(Gravity.CENTER);
        view.setPadding(0,dp(4),0,dp(6));
        deck.addView(view,MATCH_PARENT,WRAP_CONTENT);
    }

    private void action(LinearLayout parent, String text, Runnable command) {
        Button key = new Button(this);
        key.setAllCaps(false);
        key.setText(text);
        key.setTextSize(16);
        key.setMinHeight(dp(54));
        key.setOnClickListener(v -> command.run());
        View.OnFocusChangeListener paint = (v,focus) -> {
            GradientDrawable bg = new GradientDrawable();
            bg.setCornerRadius(dp(18));
            bg.setColor(focus ? 0xff84f4d6 : 0xff26435a);
            key.setTextColor(focus ? 0xff112434 : 0xffffffff);
            key.setBackground(bg);
        };
        key.setOnFocusChangeListener(paint);
        paint.onFocusChange(key,false);
        boolean split = parent.getOrientation() == LinearLayout.HORIZONTAL;
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(
                split ? 0 : MATCH_PARENT,WRAP_CONTENT,split ? 1 : 0);
        params.setMargins(dp(4),dp(4),dp(4),dp(4));
        parent.addView(key,params);
    }
}

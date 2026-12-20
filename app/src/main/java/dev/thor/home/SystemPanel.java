package dev.thor.home;

import android.app.Activity;
import android.app.Dialog;
import android.app.NotificationManager;
import android.net.wifi.WifiManager;
import android.content.Intent;
import android.content.res.ColorStateList;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.media.AudioManager;
import android.net.Uri;
import android.provider.Settings;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.SeekBar;
import android.widget.TextView;
import android.widget.Toast;

import static android.view.ViewGroup.LayoutParams.MATCH_PARENT;
import static android.view.ViewGroup.LayoutParams.WRAP_CONTENT;

/** All system changes originate from physical interaction with native controls. */
final class SystemPanel extends Dialog {
    private static final int MINT = 0xff84f4d6, INK = 0xff112434, WHITE = 0xffeff7ff;
    private static final int MUSIC = AudioManager.STREAM_MUSIC;
    private final Activity host;
    private final AudioManager audio;
    private final TextView volumeLabel, brightnessLabel, explanation;
    private final SeekBar volume, brightness;
    private final Button permission;
    private final LinearLayout main, setup;
    private final Button setupButton, back;
    private final ScrollView scroll;

    // Only device-wide public states. No SSID, paired device or notification data.
    static String states(Activity host){
        String wifi="Settings", dnd="Sound settings";
        try {
            int state=host.getApplicationContext().getSystemService(WifiManager.class).getWifiState();
            if(state==WifiManager.WIFI_STATE_ENABLED)wifi="On";
            else if(state==WifiManager.WIFI_STATE_DISABLED)wifi="Off";
            else if(state==WifiManager.WIFI_STATE_ENABLING)wifi="Starting";
            else if(state==WifiManager.WIFI_STATE_DISABLING)wifi="Stopping";
        }catch(RuntimeException ignored){}
        try {
            int state=host.getSystemService(NotificationManager.class).getCurrentInterruptionFilter();
            if(state==NotificationManager.INTERRUPTION_FILTER_ALL)dnd="Off";
            else if(state==NotificationManager.INTERRUPTION_FILTER_ALARMS ||
                    state==NotificationManager.INTERRUPTION_FILTER_NONE ||
                    state==NotificationManager.INTERRUPTION_FILTER_PRIORITY)dnd="On";
        }catch(RuntimeException ignored){}
        return wifi+"|"+dnd;
    }

    static void openTile(Activity host,String value){
        // Do not use hidden StatusBarManager APIs or request device admin privileges.
        String[] actions;
        if("wifi".equals(value))actions=new String[]{Settings.Panel.ACTION_WIFI,Settings.ACTION_WIFI_SETTINGS};
        else if("bluetooth".equals(value))actions=new String[]{Settings.ACTION_BLUETOOTH_SETTINGS};
        else if("dnd".equals(value))actions=new String[]{Settings.ACTION_SOUND_SETTINGS};
        else return;
        for(String action:actions){
            try {host.startActivity(new Intent(action));return;}
            catch(RuntimeException unsupported){ /* Try the next documented fallback. */ }
        }
        Toast.makeText(host,"Swipe down twice from the top edge for Android Quick Settings.",Toast.LENGTH_LONG).show();
    }

    static void addQuickRow(Activity host, LinearLayout parent) {
        LinearLayout row=new LinearLayout(host);
        row.setOrientation(LinearLayout.HORIZONTAL);
        int space=Math.round(host.getResources().getDisplayMetrics().density*3);
        String[] actions={"wifi","bluetooth","dnd"};
        String[] labels={"Wi-Fi","Bluetooth","Do Not Disturb"};
        for(int i=0;i<actions.length;i++){
            String action=actions[i];
            Button tile=new Button(host);
            tile.setText(labels[i]);
            tile.setContentDescription(labels[i]+" settings");
            tile.setAllCaps(false);
            tile.setTextSize(14);
            tile.setPadding(space,space,space,space);
            tile.setMinimumHeight(Math.round(host.getResources().getDisplayMetrics().density*48));
            tile.setOnClickListener(v->openTile(host,action));
            int[][] states={{android.R.attr.state_pressed},{android.R.attr.state_focused},{}};
            GradientDrawable bg=new GradientDrawable();
            bg.setColor(new ColorStateList(states,new int[]{MINT,MINT,0xff243d53}));
            bg.setCornerRadius(space*4f);
            tile.setBackground(bg);
            tile.setTextColor(new ColorStateList(states,new int[]{INK,INK,WHITE}));
            LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,WRAP_CONTENT,1);
            lp.setMargins(space,space,space,space);
            row.addView(tile,lp);
        }
        parent.addView(row,MATCH_PARENT,WRAP_CONTENT);
    }

    static void show(Activity host) {
        if (!host.isFinishing() && !host.isDestroyed()) new SystemPanel(host).show();
    }

    private SystemPanel(Activity host) {
        super(host, android.R.style.Theme_Material_NoActionBar_Fullscreen);
        this.host = host;
        audio = host.getSystemService(AudioManager.class);
        setOwnerActivity(host);
        setTitle("System controls");
        LinearLayout body = new LinearLayout(getContext());
        body.setOrientation(LinearLayout.VERTICAL);
        body.setPadding(dp(24),dp(12),dp(24),dp(24));
        scroll = new ScrollView(getContext());
        scroll.setBackground(new android.graphics.drawable.ColorDrawable(0xff101f33));
        scroll.addView(body,MATCH_PARENT,WRAP_CONTENT);
        setContentView(scroll);

        main = new LinearLayout(getContext());
        main.setOrientation(LinearLayout.VERTICAL);
        body.addView(main,MATCH_PARENT,WRAP_CONTENT);
        setup = new LinearLayout(getContext());
        setup.setOrientation(LinearLayout.VERTICAL);
        body.addView(setup,MATCH_PARENT,WRAP_CONTENT);
        setup.setVisibility(View.GONE);
        LinearLayout top = row(main);
        label(top,"System controls",23,WHITE);
        button(top,"Done",this::dismiss);
        LinearLayout controls = row(main);
        LinearLayout left = column(controls), right = column(controls);
        volumeLabel = label(left,"Media volume",16,WHITE);
        volume = slider(left,"Media volume",1,15);
        brightnessLabel = label(right,"System brightness",16,WHITE);
        brightness = slider(right,"System brightness",13,255);
        brightness.setKeyProgressIncrement(12);
        explanation = label(main,"",13,0xffc4d8e8);
        setupButton = button(row(main),"Device setup",()->switchLayer(true));
        LinearLayout setupTitle = row(setup);
        label(setupTitle,"Device setup",23,WHITE);
        back = button(setupTitle,"Back",()->switchLayer(false));
        label(setup,"These shortcuts open Android panels. Brightness access is optional and can be revoked here.",13,0xffc4d8e8);

        LinearLayout gates = row(setup);
        permission = button(gates,"Brightness access",() -> open(new Intent(
                Settings.ACTION_MANAGE_WRITE_SETTINGS,Uri.parse("package:"+host.getPackageName()))));
        shortcut(gates,"Display",Settings.ACTION_DISPLAY_SETTINGS);
        shortcut(gates,"All settings",Settings.ACTION_SETTINGS);

        label(setup,"Connection & playback",15,MINT);
        LinearLayout network = row(setup);
        shortcut(network,"Internet",Settings.Panel.ACTION_INTERNET_CONNECTIVITY,Settings.ACTION_WIRELESS_SETTINGS);
        shortcut(network,"Wi-Fi",Settings.Panel.ACTION_WIFI,Settings.ACTION_WIFI_SETTINGS);
        shortcut(network,"Bluetooth",Settings.ACTION_BLUETOOTH_SETTINGS);
        LinearLayout sound = row(setup);
        shortcut(sound,"Mixer",Settings.Panel.ACTION_VOLUME,Settings.ACTION_SOUND_SETTINGS);
        shortcut(sound,"Sound",Settings.ACTION_SOUND_SETTINGS);
        shortcut(sound,"Notification settings",Settings.ACTION_ALL_APPS_NOTIFICATION_SETTINGS);

        label(setup,"Device & applications",15,MINT);
        LinearLayout power = row(setup);
        shortcut(power,"Battery saver",Settings.ACTION_BATTERY_SAVER_SETTINGS);
        shortcut(power,"Storage",Settings.ACTION_INTERNAL_STORAGE_SETTINGS);
        shortcut(power,"Apps",Settings.ACTION_MANAGE_APPLICATIONS_SETTINGS);
        LinearLayout defaults = row(setup);
        shortcut(defaults,"Home app",Settings.ACTION_HOME_SETTINGS);
        shortcut(defaults,"Keyboard",Settings.ACTION_INPUT_METHOD_SETTINGS);
        shortcut(defaults,"Accessibility",Settings.ACTION_ACCESSIBILITY_SETTINGS);
        LinearLayout more = row(setup);
        shortcut(more,"Location",Settings.ACTION_LOCATION_SOURCE_SETTINGS);
        shortcut(more,"Security",Settings.ACTION_SECURITY_SETTINGS);
        shortcut(more,"Privacy",Settings.ACTION_PRIVACY_SETTINGS);
        LinearLayout info = row(setup);
        shortcut(info,"Date & time",Settings.ACTION_DATE_SETTINGS);
        shortcut(info,"Language",Settings.ACTION_LOCALE_SETTINGS);
        shortcut(info,"About device",Settings.ACTION_DEVICE_INFO_SETTINGS);
        refresh();
    }

    @Override public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        if (focused && brightness != null) refresh();
    }

    private void switchLayer(boolean toSetup) {
        main.setVisibility(toSetup ? View.GONE : View.VISIBLE);
        setup.setVisibility(toSetup ? View.VISIBLE : View.GONE);
        if (toSetup) back.requestFocus();
        else setupButton.requestFocus();
        scroll.scrollTo(0,0);
    }

    @Override public void onBackPressed() {
        if (setup.isShown()) switchLayer(false);
        else dismiss();
    }

    @Override public boolean onKeyDown(int code, KeyEvent e) {
        if (code == KeyEvent.KEYCODE_BUTTON_B) { if(e.getRepeatCount()==0) onBackPressed(); return true; }
        return super.onKeyDown(code,e);
    }

    private boolean manual() {
        return Settings.System.getInt(host.getContentResolver(),Settings.System.SCREEN_BRIGHTNESS_MODE,
                -1) == Settings.System.SCREEN_BRIGHTNESS_MODE_MANUAL;
    }

    private void refresh() {
        volume.setEnabled(false);
        brightness.setEnabled(false);
        try {
            int max = audio.getStreamMaxVolume(MUSIC);
            volume.setMax(max);
            volume.setMin(audio.getStreamMinVolume(MUSIC));
            volume.setProgress(audio.getStreamVolume(MUSIC));
            volume.setKeyProgressIncrement(1);
            volume.setEnabled(!audio.isVolumeFixed() && max > volume.getMin());
            volumeLabel.setText("Media volume  ·  "+volume.getProgress()+" / "+max);
        } catch (RuntimeException unavailable) {
            volumeLabel.setText("Media volume unavailable");
        }
        try {
            boolean allowed = Settings.System.canWrite(host);
            boolean isManual = manual();
            int value = Settings.System.getInt(host.getContentResolver(),Settings.System.SCREEN_BRIGHTNESS,-1);
            boolean supported = value >= 0 && value <= 255;
            brightness.setEnabled(allowed && isManual && supported);
            brightness.setProgress(value);
            brightnessLabel.setText("System brightness  ·  "+(supported ? percent(value) : "Device controlled"));
            permission.setText(allowed ? "Manage access" : "Brightness access");
            String note;
            if (!supported) note = "Use Device setup → Display for this brightness range.";
            else if (!isManual) note = "Automatic brightness • Switch to manual in Device setup → Display.";
            else if (!allowed) note = "Read only • Grant brightness access in Device setup to use the slider.";
            else note = "Changes apply across apps. Revoke brightness access in Device setup.";
            if (!allowed && (!isManual || !supported)) note += " Brightness access is off.";
            if (host.getWindow().getAttributes().screenBrightness >= 0)
                note += " Launcher brightness overrides the system level while in Cartigan.";
            explanation.setText(note);
        } catch (RuntimeException unavailable) {
            brightnessLabel.setText("Brightness unavailable");
            explanation.setText("Open Device setup → Display to adjust brightness.");
        }
    }

    private static String percent(int value) { return Math.round(100f*value/255)+"%"; }

    private void adjust(SeekBar bar, int value) {
        try {
            if (bar == volume) {
                audio.setStreamVolume(MUSIC,value,0);
                int actual = audio.getStreamVolume(MUSIC);
                volumeLabel.setText("Media volume  ·  "+actual+" / "+volume.getMax());
                if (actual != value) volume.setProgress(actual);
            } else if (Settings.System.canWrite(host) && manual() &&
                    Settings.System.putInt(host.getContentResolver(),Settings.System.SCREEN_BRIGHTNESS,value)) {
                brightnessLabel.setText("System brightness  ·  "+percent(value));
            } else {
                refresh();
                notice("Use Display to change brightness.");
            }
        } catch (RuntimeException denied) {
            refresh();
            notice("Android blocked this change. Try All settings.");
        }
    }

    private SeekBar slider(LinearLayout parent, String desc, int min, int max) {
        SeekBar bar = new SeekBar(getContext());
        bar.setContentDescription(desc);
        bar.setMax(max);
        bar.setMin(min);
        bar.setThumbTintList(ColorStateList.valueOf(MINT));
        bar.setProgressTintList(ColorStateList.valueOf(MINT));
        bar.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            @Override public void onProgressChanged(SeekBar bar, int value, boolean user) {
                if (user && bar.isEnabled()) adjust(bar,value);
            }
            @Override public void onStartTrackingTouch(SeekBar bar) {}
            @Override public void onStopTrackingTouch(SeekBar bar) { refresh(); }
        });
        bar.setOnFocusChangeListener((v,focused)->v.setBackgroundColor(focused?0x335bffff:0));
        parent.addView(bar,MATCH_PARENT,dp(48));
        return bar;
    }

    private void notice(String text) { Toast.makeText(host,text,Toast.LENGTH_SHORT).show(); }

    private void open(Intent... choices) {
        for (Intent intent : choices) {
            try { host.startActivity(intent); return; }
            catch (RuntimeException unavailable) { /* OEM builds may omit individual panels. */ }
        }
        notice("Unavailable on this device. Try All settings.");
    }

    private void shortcut(LinearLayout parent, String name, String... actions) {
        button(parent,name,()->{
            Intent[] options = new Intent[actions.length];
            for (int i=0;i<actions.length;i++) options[i]=new Intent(actions[i]);
            open(options);
        });
    }

    private int dp(int value) {
        return Math.round(value*getContext().getResources().getDisplayMetrics().density);
    }

    private LinearLayout row(LinearLayout parent) {
        LinearLayout row = new LinearLayout(getContext());
        row.setGravity(Gravity.CENTER_VERTICAL);
        parent.addView(row,MATCH_PARENT,WRAP_CONTENT);
        return row;
    }

    private LinearLayout column(LinearLayout row) {
        LinearLayout col = new LinearLayout(getContext());
        col.setOrientation(LinearLayout.VERTICAL);
        row.addView(col,new LinearLayout.LayoutParams(0,WRAP_CONTENT,1));
        return col;
    }

    private TextView label(LinearLayout parent,String text,int size,int color) {
        TextView label = new TextView(getContext());
        label.setText(text);
        label.setTextColor(color);
        label.setTypeface(Typeface.create("sans-serif-medium",Typeface.NORMAL));
        label.setTextSize(size);
        label.setPadding(dp(6),dp(9),dp(6),dp(6));
        if (parent.getOrientation()==LinearLayout.HORIZONTAL)
            parent.addView(label,new LinearLayout.LayoutParams(0,WRAP_CONTENT,3));
        else parent.addView(label,MATCH_PARENT,WRAP_CONTENT);
        return label;
    }

    private Button button(LinearLayout parent,String name,Runnable run) {
        Button b = new Button(getContext());
        b.setText(name);
        b.setAllCaps(false);
        b.setTextSize(15);
        b.setMinHeight(dp(48));
        b.setPadding(dp(5),dp(6),dp(5),dp(6));
        GradientDrawable shape = new GradientDrawable();
        shape.setCornerRadius(dp(15));
        int[][] states = {{android.R.attr.state_pressed},{android.R.attr.state_focused},{}};
        shape.setColor(new ColorStateList(states,new int[]{0xff58cdb8,MINT,0xff243d53}));
        b.setBackground(shape);
        b.setTextColor(new ColorStateList(states,new int[]{INK,INK,WHITE}));
        b.setOnClickListener(v->run.run());
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(0,WRAP_CONTENT,1);
        lp.setMargins(dp(4),dp(4),dp(4),dp(4));
        parent.addView(b,lp);
        return b;
    }
}

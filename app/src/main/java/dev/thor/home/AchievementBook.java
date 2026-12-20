package dev.thor.home;

import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.util.JsonReader;
import android.util.JsonToken;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;
import android.widget.Toast;

import org.json.JSONArray;
import org.json.JSONObject;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/** A user-chosen local snapshot, with no account, API key, or retained URI. */
final class AchievementBook {
    private static final int PICK = 6580, MAX_BYTES = 1024 * 1024, PAGE = 6;
    private final Activity host;
    private final SharedPreferences prefs;
    private final ExecutorService reader = Executors.newSingleThreadExecutor();
    private ConsoleDialog dialog;
    private boolean closed;
    private int serial;

    AchievementBook(Activity host) {
        this.host = host;
        prefs = host.getSharedPreferences("achievement-book", Context.MODE_PRIVATE);
    }

    private static String title(JsonReader in) throws IOException {
        if (in.peek()!=JsonToken.STRING) throw new IOException();
        String name=in.nextString().replaceAll("[\\p{Cc}\\p{Cf}]"," ").trim();
        if (name.isEmpty() || name.length()>180) throw new IOException();
        return name;
    }

    private static int count(JsonReader in) throws IOException {
        String value=in.nextString();
        if (!value.matches("[0-9]{1,6}")) throw new IOException();
        return Integer.parseInt(value);
    }

    private static JSONArray parse(InputStream stream) throws Exception {
        ByteArrayOutputStream out=new ByteArrayOutputStream();
        byte[] block=new byte[8192];
        for (int n;(n=stream.read(block))!=-1;) {
            if (Thread.currentThread().isInterrupted() || out.size()+n>MAX_BYTES) throw new IOException();
            out.write(block,0,n);
        }
        JSONArray entries=new JSONArray();
        try (JsonReader in=new JsonReader(new InputStreamReader(
                new ByteArrayInputStream(out.toByteArray()),StandardCharsets.UTF_8.newDecoder()))) {
            in.beginArray();
            while (in.hasNext()) {
                if (entries.length()>=250) throw new IOException();
                String game=null, platform="";
                int earned=-1, possible=-1, hardcore=0;
                in.beginObject();
                while (in.hasNext()) {
                    switch (in.nextName()) {
                        case "Title": game=title(in); break;
                        case "ConsoleName": platform=title(in); break;
                        case "NumAchieved": earned=count(in); break;
                        case "NumPossibleAchievements": possible=count(in); break;
                        case "NumAchievedHardcore": hardcore=count(in); break;
                        default: in.skipValue();
                    }
                }
                in.endObject();
                if (game==null || earned<0 || possible<earned || hardcore>possible) throw new IOException();
                entries.put(new JSONObject().put("game",game).put("platform",platform)
                        .put("earned",earned).put("possible",possible).put("hardcore",hardcore));
            }
            in.endArray();
            if (entries.length()==0 || in.peek()!=JsonToken.END_DOCUMENT) throw new IOException();
        }
        return entries;
    }

    boolean result(int request,int result,Intent data) {
        if (request!=PICK) return false;
        if (closed || result!=Activity.RESULT_OK || data==null) return true;
        Uri uri=data.getData();
        if (uri==null || !"content".equals(uri.getScheme())) return true;
        int token=++serial;
        reader.execute(()->{
            try (InputStream input=host.getContentResolver().openInputStream(uri)) {
                JSONArray games=parse(input);
                host.runOnUiThread(()->{
                    if (closed || serial!=token || host.isFinishing()) return;
                    prefs.edit().putString("games",games.toString()).apply();
                    render(games,0);
                });
            } catch (Exception badFile) {
                host.runOnUiThread(()->{
                    if (!closed && serial==token)
                        toast("Choose a recent-games JSON list of 1–250 games, up to 1 MB. Previous data kept.");
                });
            }
        });
        return true;
    }

    private void pick() {
        Intent selector=new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
                .putExtra(Intent.EXTRA_LOCAL_ONLY,true).setType("*/*")
                .putExtra(Intent.EXTRA_MIME_TYPES,new String[]{"application/json","text/plain","text/json","application/octet-stream"});
        try { host.startActivityForResult(selector,PICK); }
        catch (RuntimeException missing) { toast("No local file picker is available."); }
    }

    private void toast(String message) { Toast.makeText(host,message,Toast.LENGTH_LONG).show(); }

    void show() {
        JSONArray games;
        try { games=new JSONArray(prefs.getString("games","[]")); }
        catch (Exception malformed) { games=new JSONArray(); }
        render(games,0);
    }

    private void label(LinearLayout box,String text,int size,int color) {
        TextView line=new TextView(host);
        line.setTextSize(size);
        line.setTextColor(color);
        line.setText(text);
        line.setPadding(0,size,0,4);
        box.addView(line);
    }

    private void action(LinearLayout row,String text,Runnable callback) {
        Button button=new Button(host);
        ConsoleDialog.style(button,true);
        button.setText(text);
        button.setOnClickListener(v->callback.run());
        int gap=Math.round(3*host.getResources().getDisplayMetrics().density);
        LinearLayout.LayoutParams slot=new LinearLayout.LayoutParams(0,-2,1);
        slot.setMargins(gap,gap,gap,gap);
        row.addView(button,slot);
    }

    private void render(JSONArray games,int start) {
        if (closed || host.isFinishing() || host.isDestroyed()) return;
        if (dialog!=null) dialog.dismiss();
        int end=Math.min(games.length(),start+PAGE);
        LinearLayout box=new LinearLayout(host);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setBackground(new GradientDrawable(GradientDrawable.Orientation.TL_BR,
                new int[]{0xff153b46,0xff102136,0xff090f21}));
        int pad=Math.round(18*host.getResources().getDisplayMetrics().density);
        ((GradientDrawable)box.getBackground()).setCornerRadius(pad);
        box.setPadding(pad,pad,pad,pad);
        label(box,"RetroAchievements",22,0xffffffff);
        label(box,games.length()==0?
                "Import a local recent-games JSON file. Only game names, consoles and totals stay on this device.":
                "Offline snapshot   ·   "+(start+1)+"–"+end+" of "+games.length()+"   ·   Import replaces this list.",14,0xff93edda);
        LinearLayout row=new LinearLayout(host);
        box.addView(row);
        action(row,"Import",this::pick);
        if (games.length()>0) action(row,"Clear",()->new ConsoleDialog.Builder(host)
                .setTitle("Clear saved totals?").setMessage("Your original JSON file will stay in place.")
                .setPositiveButton("Clear",(d,w)->{serial++;prefs.edit().clear().apply();show();})
                .setNegativeButton("Cancel",null).show().focusCancel());
        action(row,"Done",()->dialog.dismiss());
        if (games.length()>PAGE) {
            LinearLayout pages=new LinearLayout(host);
            box.addView(pages);
            if (start>0) action(pages,"Previous",()->render(games,start-PAGE));
            if (end<games.length()) action(pages,"Next",()->render(games,end));
        }
        for (int i=start;i<end;i++) {
            JSONObject game=games.optJSONObject(i);
            if(game==null)continue;
            String platform=game.optString("platform");
            label(box,game.optString("game")+(platform.isEmpty()?"":"   ·   "+platform),17,0xffeff7ff);
            label(box,game.optInt("earned")+" / "+game.optInt("possible")+" earned    ·    "+
                    game.optInt("hardcore")+" hardcore",14,0xff93edda);
            box.getChildAt(box.getChildCount()-1).setFocusable(true);
        }
        dialog=new ConsoleDialog.Builder(host).setView(box).create();
        dialog.show();
        dialog.getWindow().getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY |
                View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_FULLSCREEN);
    }

    void close() {
        closed=true;
        reader.shutdownNow();
        if (dialog!=null) dialog.dismiss();
    }
}

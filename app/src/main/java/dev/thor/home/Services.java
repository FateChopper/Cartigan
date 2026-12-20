package dev.thor.home;

import android.app.Activity;
import android.content.ClipData;
import android.database.Cursor;
import android.provider.OpenableColumns;
import java.nio.ByteBuffer;
import java.text.Normalizer;
import java.util.HashMap;
import java.util.LinkedHashSet;
import java.util.Locale;
import java.util.Map;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.net.Uri;
import android.graphics.ImageDecoder;
import android.graphics.drawable.GradientDrawable;
import android.widget.ProgressBar;
import android.widget.TextView;
import android.view.View;
import android.view.WindowManager;
import android.widget.ImageView;
import android.widget.LinearLayout;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.function.BiConsumer;
import java.util.regex.Pattern;
import javax.net.ssl.HttpsURLConnection;

/** Explicit user actions only. Credentials never enter the WebView or profile. */
final class Services {
    private static final String GRID = "https://www.steamgriddb.com/api/v2/";
    private final Activity a;
    private final Storage storage;
    private final BiConsumer<String, String> event;
    private final ExecutorService worker = Executors.newSingleThreadExecutor();
    private String grid = "", username = "", ra = "";
    private ConsoleDialog dialog;
    private ServiceKeys keyForm;
    private int keyRequest;
    private boolean artworkConfigured;
    private String accent;
    private boolean dark;
    private final LocalArt local;
    private boolean busy;
    private volatile int generation;

    Services(Activity a, Storage storage, BiConsumer<String, String> event) {
        this.a = a;
        this.local = new LocalArt(a,storage,event);
        this.storage = storage;
        this.event = event;
    }

    private void status(String message) { event.accept("status", message); }

    void run(String action, String id, String title) {
        if (action == null || worker.isShutdown()) return;
        if (scrape.active(generation) && ("keys".equals(action) || "ra".equals(action) || "art".equals(action))) {
            status("Finish or stop the current scrape first.");
            return;
        }
        String name = title == null ? "" : title.trim();
        if (name.length() > 160) name = name.substring(0,160);
        try {
            switch (action) {
                case "forget":
                    clear();
                    status("Service keys cleared");
                    break;
                case "keys": keys(ServiceKeys.Goal.SESSION, null); break;
                case "localArt": local.run(action,id,name); break;
                case "art":
                    if (id == null || id.isEmpty()) { status("Select a game first"); return; }
                    final String term = name;
                    if (grid.isEmpty()) keys(ServiceKeys.Goal.COVERS, () -> search(id, term));
                    else search(id, term);
                    break;
                case "ra":
                    if (ra.isEmpty() || username.isEmpty()) keys(ServiceKeys.Goal.PROFILE, this::profile);
                    else profile();
                    break;
                case "steam":
                    browse("https://store.steampowered.com/search/?term=" + Uri.encode(name));
                    break;
                case "steamlink":
                    Intent link = a.getPackageManager().getLaunchIntentForPackage("com.valvesoftware.steamlink");
                    if (link == null) status("Install Steam Link to stream from your PC");
                    else a.startActivity(link);
                    break;
                case "discord":
                    Intent share = new Intent(Intent.ACTION_SEND).setType("text/plain")
                        .putExtra(Intent.EXTRA_TEXT, "Playing " + name.replace("@","@\u200b") + " on AYN Thor")
                        .setPackage("com.discord");
                    try { a.startActivity(share); }
                    catch (ActivityNotFoundException missing) {
                        a.startActivity(Intent.createChooser(share.setPackage(null), "Share game"));
                    }
                    break;
                default: status("Unknown service");
            }
        } catch (ActivityNotFoundException | SecurityException e) {
            status("No compatible app available");
        }
    }

    boolean result(int requestCode, int resultCode, Intent data) {
        return local.result(requestCode,resultCode,data);
    }

    private void browse(String url) {
        try { a.startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(url))); }
        catch (ActivityNotFoundException | SecurityException e) { status("No browser available"); }
    }

    void setPalette(String accent, boolean dark) {
        this.accent = accent;
        this.dark = dark;
    }

    private void show(ConsoleDialog.Builder builder) {
        if (a.isFinishing() || a.isDestroyed() || worker.isShutdown()) return;
        if (dialog != null) dialog.dismiss();
        dialog = builder.create();
        dialog.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
        dialog.setOnDismissListener(d -> { if (dialog == d) dialog = null; });
        dialog.show();
    }

    private void keys(ServiceKeys.Goal goal, Runnable resume) {
        if (a.isFinishing() || a.isDestroyed() || worker.isShutdown() || keyForm != null) return;
        if (dialog != null) dialog.dismiss();
        final Object owner = storage.profileIdentity();
        // A single-service form never receives or updates the other service's keys.
        boolean covers = goal != ServiceKeys.Goal.PROFILE;
        boolean records = goal != ServiceKeys.Goal.COVERS;
        int request = ++keyRequest;
        keyForm = new ServiceKeys(a, goal, accent, dark,
                covers ? grid : "", records ? username : "", records ? ra : "", (artwork, user, api) -> {
            if (request != keyRequest || worker.isShutdown() || owner != storage.profileIdentity()
                    || a.isFinishing() || a.isDestroyed()) return;
            keyRequest++;
            invalidateRequests();
            if (covers) {
                grid = artwork;
                artworkConfigured = true; // A blank key skips SteamGridDB by choice.
            }
            if (records) {
                username = user;
                ra = api;
            }
            if (resume != null) resume.run();
            else status("Session updated");
        });
        keyForm.setOnDismissListener(d -> { if (keyForm == d) keyForm = null; });
        keyForm.show();
    }

    private static String text(JSONObject object,String key) {
        return object.isNull(key) ? "" : object.optString(key,"").trim();
    }

    private static String points(JSONObject p,String field) {
        long n=p.optLong(field,-1);
        return n<0 ? "—" : java.text.NumberFormat.getIntegerInstance().format(n);
    }

    private void unlocks(String user) {
        final String token=ra;
        request("Loading recent unlocks…", () -> {
            String url="https://retroachievements.org/API/API_GetUserRecentAchievements.php?m=1440&u="
                + Uri.encode(user) + "&y=" + Uri.encode(token);
            JSONArray list=new JSONArray(new String(fetch(url,null,1024*1024),StandardCharsets.UTF_8));
            StringBuilder summary=new StringBuilder();
            for(int i=0;i<Math.min(20,list.length());i++){
                JSONObject row=list.optJSONObject(i);
                if(row==null)continue;
                if(summary.length()>0)summary.append("\n\n");
                summary.append(text(row,"Title")).append("  ·  ").append(points(row,"Points")).append(" pts");
                if(row.optInt("HardcoreMode")==1)summary.append("  ·  Hardcore");
                summary.append("\n").append(text(row,"GameTitle"));
                String date=text(row,"Date");
                if(!date.isEmpty()) summary.append("\n").append(date);
            }
            String result=summary.length()==0?"No unlocks in the last 24 hours.":summary.toString();
            return () -> show(new ConsoleDialog.Builder(a).setTitle("Recent unlocks · 24 hours")
                .setMessage(result).setNegativeButton("Close",null)
                .setPositiveButton("Profile",(d,w)->profile()));
        });
    }

    private void profile() {
        final String user = username, token = ra;
        if (user.isEmpty() || token.isEmpty()) { status("Username and RetroAchievements key required"); return; }
        request("Loading RetroAchievements…", () -> {
            JSONObject p = json("https://retroachievements.org/API/API_GetUserProfile.php?u="
                + Uri.encode(user) + "&y=" + Uri.encode(token), null);
            String nick=text(p,"User");
            if(nick.isEmpty()) throw new ServiceError("Profile unavailable. Check your username and Web API key.");
            return () -> dashboard(p);
        });
    }

    private int dp(int value) {
        return Math.round(a.getResources().getDisplayMetrics().density * value);
    }

    private LinearLayout panel() {
        LinearLayout panel = new LinearLayout(a);
        panel.setOrientation(LinearLayout.VERTICAL);
        panel.setPadding(dp(18), dp(14), dp(18), dp(14));
        GradientDrawable background = new GradientDrawable(GradientDrawable.Orientation.TL_BR,
            new int[]{0xff192d43, 0xff111726});
        background.setCornerRadius(dp(18));
        panel.setBackground(background);
        return panel;
    }

    private void label(LinearLayout panel, String value, int size, int color) {
        if (value.isEmpty()) return;
        TextView line = new TextView(a);
        line.setText(value);
        line.setTextSize(size);
        line.setTextColor(color);
        line.setPadding(0, dp(3), 0, dp(3));
        panel.addView(line);
    }

    private void dashboard(JSONObject profile) {
        String user = text(profile, "User");
        LinearLayout info = panel();
        label(info, "RETROACHIEVEMENTS", 12, 0xff88ebe2);
        label(info, user, 25, 0xffffffff);
        label(info, points(profile, "TotalPoints") + " hardcore  ·  "
            + points(profile, "TotalSoftcorePoints") + " softcore", 17, 0xffffdb94);
        label(info, points(profile, "TotalTruePoints") + " RetroPoints", 14, 0xffbdd6f1);
        label(info, text(profile, "RichPresenceMsg"), 15, 0xfff1f6ff);
        label(info, text(profile, "Motto"), 14, 0xffbdd6f1);
        show(new ConsoleDialog.Builder(a).setView(info)
            .setNegativeButton("Close", null)
            .setNeutralButton("Unlocks", (d,w) -> unlocks(user))
            .setPositiveButton("Progress", (d,w) -> progress(profile)));
    }

    private void progress(JSONObject profile) {
        final String user = text(profile, "User"), token = ra;
        request("Loading recent games…", () -> {
            String url = "https://retroachievements.org/API/API_GetUserRecentlyPlayedGames.php?c=10&u="
                + Uri.encode(user) + "&y=" + Uri.encode(token);
            JSONArray list = new JSONArray(new String(fetch(url, null, 1024*1024), StandardCharsets.UTF_8));
            return () -> {
                LinearLayout panel = panel();
                label(panel, "RECENT GAMES   ·   " + user, 13, 0xff88ebe2);
                if (list.length() == 0) label(panel, "No recently played games.", 16, 0xffffffff);
                for (int i = 0; i < Math.min(10, list.length()); i++) {
                    JSONObject game = list.optJSONObject(i);
                    if (game == null) continue;
                    label(panel, text(game, "Title"), 18, 0xffffffff);
                    int total = game.optInt("NumPossibleAchievements", game.optInt("AchievementsTotal"));
                    String detail = total > 0
                        ? points(game,"NumAchieved") + " / " + total + " unlocked  ·  "
                            + points(game,"NumAchievedHardcore") + " hardcore"
                        : "No achievement set";
                    label(panel, text(game, "ConsoleName") + "   ·   " + detail, 14, 0xffbdd6f1);
                    if (total > 0) {
                        ProgressBar bar = new ProgressBar(a, null, android.R.attr.progressBarStyleHorizontal);
                        bar.setMax(total);
                        bar.setProgress(game.optInt("NumAchieved"));
                        bar.setProgressTintList(android.content.res.ColorStateList.valueOf(0xff88ebe2));
                        bar.setProgressBackgroundTintList(android.content.res.ColorStateList.valueOf(0xff405773));
                        panel.addView(bar);
                    }
                }
                show(new ConsoleDialog.Builder(a).setView(panel)
                    .setNegativeButton("Close", null)
                    .setNeutralButton("Dashboard", (d,w) -> dashboard(profile))
                    .setPositiveButton("View profile", (d,w) ->
                        browse("https://retroachievements.org/user/" + Uri.encode(user))));
            };
        });
    }

    private final ScrapeRun scrape = new ScrapeRun();
    private String sourceOrder = ScrapeRun.DEFAULT;

    void scrapeForeground(boolean visible) {
        scrape.foreground(visible);
        if (visible && scrape.active(generation)) sendScrape();
    }

    void scrapeControl(int ticket, String action) {
        if (ticket!=generation || !scrape.active(ticket)) return;
        if ("stop".equals(action)) {
            cancelFill(ticket);
        } else if ("pause".equals(action) || "resume".equals(action)) {
            scrape.pause(ticket,"pause".equals(action));
            sendScrape();
        }
    }

    private void sendScrape() {
        event.accept("scrapeRun",scrape.snapshot());
    }

    private void beginScrape(int ticket, int total, String method) {
        if (dialog!=null) dialog.dismiss();
        scrape.begin(ticket,total,method);
        sendScrape();
    }

    private void scrapeProgress(int ticket, int done, int matched) {
        if (scrape.update(ticket,done,matched,android.os.SystemClock.elapsedRealtime())) {
            a.runOnUiThread(()->{ if (scrape.active(ticket)) sendScrape(); });
        }
    }

    private int libraryVersion;
    private boolean filling;
    private java.util.concurrent.Future<?> activeScrape;

    // A new profile must never inherit account access from the prior player.
    // A routine ROM rescan, in contrast, retains the current session.
    void profileChanged() {
        clear();
        libraryChanged();
    }

    void libraryChanged() {
        local.libraryChanged();
        libraryVersion++;
        if (filling) stopFill("Library changed. Reopen cover search.");
    }

    private static String searchTitle(String raw) {
        return ScrapeNames.clean(raw);
    }

    private static final class Scrape {
        final String id,title,system;
        final boolean metadata,art;
        Scrape(String id,String title,String system,boolean hasMetadata,boolean locked,boolean hasArt,boolean protectedArt,boolean refresh){
            this.id=id; this.title=title; this.system=system;
            metadata=!locked && (refresh || !hasMetadata);
            art=!protectedArt && (refresh || !hasArt);
        }
        boolean eligible(){return metadata || art;}
    }

    // Fetch once per platform and cleaned title. Eligibility remains per ROM:
    // a metadata-only sibling must not prevent another disc receiving its cover.
    private static final class Lookup {
        final java.util.List<Scrape> members = new java.util.ArrayList<>();
        Scrape request;
        void add(Scrape row) {
            members.add(row);
            if (request == null || (!request.art && row.art)) request = row;
        }
    }

    private static java.util.Collection<Lookup> plan(Iterable<Scrape> rows) {
        Map<String,Lookup> groups = new java.util.LinkedHashMap<>();
        for (Scrape row : rows) {
            String key = row.system.isEmpty() || row.system.length()>64 ||
                    row.system.indexOf('\0')>=0 || row.system.equals("Unknown")
                    ? row.id : row.system + '\0' + row.title.toLowerCase(Locale.ROOT);
            groups.computeIfAbsent(key, ignored -> new Lookup()).add(row);
        }
        return groups.values();
    }

    void prepare(String json,boolean importFiles) {
        if (busy || worker.isShutdown()) { status("Wait for the current request"); return; }
        final int version=libraryVersion;
        final Object profile=storage.profileIdentity();
        if (profile==null) { status("Wait for your library to load."); return; }
        final int ticket=++generation;
        busy=filling=true;
        show(new ConsoleDialog.Builder(a).setTitle(importFiles?"Local covers":"Scrape")
            .setMessage("Checking your selection…")
            .setNegativeButton("Cancel",(d,w)->cancelFill(ticket))
            .setOnCancelListener(d->cancelFill(ticket)));
        worker.execute(()->{
            try {
                if (ticket!=generation) return;
                JSONObject request=new JSONObject(json);
                JSONArray games=request.optJSONArray("games");
                if (games==null) throw new IllegalArgumentException();
                if (importFiles) {
                    a.runOnUiThread(()->{
                        if (finishPlanning(ticket,profile,version)) local.fill(games);
                    });
                } else prepareOnline(games,ticket,profile,version,request.optBoolean("coversOnly"),
                        ScrapeRun.order(request.optString("sources","")));
            } catch (Exception invalid) {
                a.runOnUiThread(()->{ if (ticket==generation) stopFill("Could not read this selection."); });
            }
        });
    }

    private static final java.util.regex.Pattern ROM_ID=java.util.regex.Pattern.compile(
            "rom-[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}");

    private boolean finishPlanning(int ticket,Object profile,int version) {
        if (ticket!=generation) return false;
        busy=filling=false;
        if (dialog!=null) dialog.dismiss();
        return version==libraryVersion && profile==storage.profileIdentity() &&
                !a.isDestroyed() && !a.isFinishing();
    }

    private void prepareOnline(JSONArray games,int ticket,Object profile,int version,boolean coversOnly,String order) {
        java.util.LinkedHashMap<String,Scrape> missing=new java.util.LinkedHashMap<>(), refresh=new java.util.LinkedHashMap<>();
        for (int i=0; games!=null && i<games.length(); i++) {
            if (ticket!=generation) return;
            JSONObject game=games.optJSONObject(i);
            if (game==null) continue;
            String id=text(game,"id"),title=searchTitle(text(game,"title"));
            if (!ROM_ID.matcher(id).matches() || title.isEmpty()) continue;
            String system=text(game,"system");
            boolean meta=game.optBoolean("hasMetadata"),lock=game.optBoolean("locked");
            boolean art=storage.hasArt(id),keep=storage.protectedArt(id);
            // Revalidate the picker snapshot. A queued cover can finish while
            // this selection is crossing the bridge. Never request metadata here.
            if (coversOnly) {
                if (!art && !keep) missing.put(id,new Scrape(id,title,system,true,true,false,false,false));
                continue;
            }
            Scrape m=new Scrape(id,title,system,meta,lock,art,keep,false);
            Scrape r=new Scrape(id,title,system,meta,lock,art,keep,true);
            if(m.eligible()) missing.put(id,m);
            if(r.eligible()) refresh.put(id,r);
        }
        a.runOnUiThread(()->{
            if (!finishPlanning(ticket,profile,version)) return;
            sourceOrder=order;
            if (coversOnly) reviewCovers(missing,ticket,profile,version);
            else reviewFill(missing,refresh,ticket,profile,version);
        });
    }

    private void reviewCovers(Map<String,Scrape> missing,int ticket,Object profile,int version) {
        if (missing.isEmpty()) { status("No missing covers to search for."); return; }
        show(new ConsoleDialog.Builder(a).setTitle("Missing covers")
            .setMessage("Search connected services for artwork only. Existing covers and game details stay unchanged. ROMs and file paths stay on this device.")
            .setPositiveButton("Find covers ("+missing.size()+")",(d,w)->{
                if (ticket==generation) confirmFill(missing,false,version,profile);
            })
            .setNegativeButton("Cancel",null));
    }

    private void reviewFill(Map<String,Scrape> missing,Map<String,Scrape> refresh,
                            int ticket,Object profile,int version) {
        if(refresh.isEmpty()){status("No eligible titles. Local covers and edits are protected.");return;}
        show(new ConsoleDialog.Builder(a).setTitle("Scrape now")
            .setMessage("Search by title on Steam and connected services. With RetroAchievements you can also match by system. File paths and ROMs stay on this device.\n\nMissing only fills gaps. Refresh updates earlier automatic matches. Local, manually selected and older unmarked covers are preserved.")
            .setPositiveButton("Missing only ("+missing.size()+")",(d,w)->{if (ticket==generation) confirmFill(missing,false,version,profile); })
            .setNeutralButton("Refresh ("+refresh.size()+")",(d,w)->{if (ticket==generation) confirmFill(refresh,true,version,profile); })
            .setNegativeButton("Cancel",null));
    }

    private void confirmFill(Map<String,Scrape> batch,boolean refresh,int version,Object profile) {
        if(batch.isEmpty()){status("Artwork and metadata are already complete.");return;}
        Runnable start=()->{
            if (version!=libraryVersion || storage.profileIdentity()!=profile) {status("Library changed. Reopen Scrape.");return;}
            if (!busy) startFill(batch,refresh,profile);
        };
        if(!artworkConfigured) keys(ServiceKeys.Goal.SCRAPE, start); else start.run();
    }
    private static JSONObject exact(JSONArray list,String title,String field) {
        if (list == null || list.length() == 0) return null;
        String wanted = ScrapeNames.key(title);
        if (wanted.isEmpty()) return null;
        JSONObject found = null;
        for (int i = 0; i < list.length(); i++) {
            JSONObject item = list.optJSONObject(i);
            if (item == null || !wanted.equals(ScrapeNames.key(text(item,field)))) continue;
            if (found != null) return null;
            found = item;
        }
        return found;
    }
    private static byte[] coverBytes(String url) throws IOException {
        Bitmap b=downloadImage(url,1024);
        try {return jpeg(b);}finally{b.recycle();}
    }
    private static JSONArray recentArt(String user,String key) throws Exception {
        if(user.isEmpty()||key.isEmpty())return null;
        String url="https://retroachievements.org/API/API_GetUserRecentlyPlayedGames.php?c=50&u="
            +Uri.encode(user)+"&y="+Uri.encode(key);
        return new JSONArray(new String(fetch(url,null,1024*1024),StandardCharsets.UTF_8));
    }
    private static final class Match {
        String metadata;
        void record(String source,String title,long sourceId,String id,long release) throws Exception {
            if(metadata!=null || sourceId<=0 || title.isEmpty() || title.length()>160) return;
            JSONObject out=new JSONObject().put("id",id).put("title",title)
                    .put("source",source).put("sourceId",sourceId);
            if (release>0 && release<4102444800L) {
                java.util.Calendar c=java.util.Calendar.getInstance(java.util.TimeZone.getTimeZone("UTC"));
                c.setTimeInMillis(release*1000L);
                out.put("year",c.get(java.util.Calendar.YEAR));
            }
            metadata=out.toString();
        }
    }
    private byte[] fallback(Scrape task,JSONArray recent,int ticket,Match match) throws Exception {
        String title=task.title;
        if (recent==null) return matchSteam(task,ticket,match);
        int console=RaCatalogue.console(task.system);
        JSONArray candidates=new JSONArray();
        if (console>0) {
            for (int i=0;i<recent.length();i++) {
                JSONObject row=recent.optJSONObject(i);
                if (row!=null && row.optInt("ConsoleID",0)==console) candidates.put(row);
            }
        }
        JSONObject game=exact(candidates,title,"Title");
        if(game!=null&&ticket==generation){
            match.record("RetroAchievements",text(game,"Title"),game.optLong("GameID",-1),task.id,0);
            if(!task.art && match.metadata!=null)return null;
            String path=text(game,"ImageBoxArt");
            if(task.art && path.matches("/Images/[0-9]+[.]png")&&!path.equals("/Images/000000.png")){
                try {return coverBytes("https://media.retroachievements.org"+path);}
                catch (ServiceError e) {
                    if (e.getMessage().startsWith("Rate limit")) throw e;
                }
                catch(IOException unavailable){ /* continue to Steam */ }
            }
        }
        return null;
    }
    private byte[] matchSteam(Scrape task,int ticket,Match match) throws Exception {
        String title=task.title;
        if(ticket!=generation)return null;
        // Use the same public catalog for search and artwork. An unscoped
        // search can return HTTP 200 with an empty list even for known games.
        JSONObject store=json("https://store.steampowered.com/api/storesearch/?l=english&cc=US&term="+Uri.encode(title),null);
        JSONObject item=exact(store.optJSONArray("items"),title,"name");
        if(item==null||ticket!=generation||!"app".equals(item.optString("type")))return null;
        long app=item.optLong("id",-1);
        if(app<=0)return null;
        match.record("Steam",text(item,"name"),app,task.id,0);
        if(!task.art || ticket!=generation)return null;
        return steamCover(app,ticket);
    }

    // Most games still have this direct URL. Only a missing image justifies
    // another lookup. Timeouts, rejected access and rate limits propagate.
    private byte[] steamCover(long app, int ticket) throws Exception {
        if (app <= 0 || app > 0xffffffffL || ticket != generation) return null;
        String base = "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/"+app+"/";
        String direct = "library_600x900.jpg";
        try {
            return coverBytes(base+direct);
        } catch (ServiceError error) {
            if (!"No matching result".equals(error.getMessage())) throw error;
        }
        if (ticket != generation) return null;
        String query = "{\"ids\":[{\"appid\":"+app+"}],\"context\":{\"language\":\"english\",\"country_code\":\"US\"},"
                + "\"data_request\":{\"include_assets\":true}}";
        JSONObject reply = json("https://api.steampowered.com/IStoreBrowseService/GetItems/v1/?input_json="
                + Uri.encode(query),null);
        String path = steamCapsule(reply.optJSONObject("response"),app);
        if (path == null || direct.equals(path) || ticket != generation) return null;
        return coverBytes(base+path);
    }

    // Newer games have a separate asset folder per image. Never accept a
    // provider-supplied host, free-form path, or a different game's assets.
    private static final java.util.regex.Pattern CAPSULE_PATH = java.util.regex.Pattern.compile(
            "(?:[a-f0-9]{40}/)?library_(?:600x900|capsule)(?:_2x)?[.](?:jpg|png)");
    private static String steamCapsule(JSONObject response, long app) {
        JSONArray rows = response == null ? null : response.optJSONArray("store_items");
        if (rows == null || rows.length() != 1) return null;
        JSONObject row = rows.optJSONObject(0);
        if (row == null || row.optInt("success",0) != 1 || row.optInt("item_type",-1) != 0 ||
                row.optLong("appid",-1) != app || row.optLong("id",-1) != app) return null;
        JSONObject assets = row.optJSONObject("assets");
        if (assets == null) return null;
        for (String key : new String[]{"library_capsule_2x", "library_capsule"}) {
            String path = assets.optString(key,"");
            if (path.length() <= 80 && CAPSULE_PATH.matcher(path).matches()) return path;
        }
        return null;
    }

    private void stopFill(String message) {
        if (!filling) return;
        invalidateRequests();
        if (dialog!=null) dialog.dismiss();
        status(message);
    }

    private void reportFill(int ticket,Object profile,String method,String summary) {
        if (ticket!=generation || !filling) return;
        String report=scrape.finish(ticket,summary);
        invalidateRequests();
        if (dialog!=null) dialog.dismiss();
        if (profile==storage.profileIdentity() && !report.isEmpty()) event.accept("scrapeRun",report);
    }

    // Create each metadata event with its own ROM id. An image is shared
    // read-only until Storage has rechecked every member's write permissions.
    private void publish(Scrape row, Match match, byte[] image, boolean refresh, int ticket, Object profile) {
        String details = null;
        if (row.metadata && match.metadata != null) {
            try { details = new JSONObject(match.metadata).put("id",row.id).toString(); }
            catch (org.json.JSONException invalid) { return; }
        }
        final String payload = details;
        if (payload == null && (!row.art || image == null)) return;
        a.runOnUiThread(() -> {
            if (ticket != generation || a.isDestroyed() || a.isFinishing() ||
                    profile != storage.profileIdentity()) return;
            if (payload != null) event.accept("metadata",payload);
            if (row.art && image != null) storage.saveAutomatic(profile,row.id,image,refresh);
        });
    }

    private void startFill(Map<String,Scrape> batch,boolean refresh,Object profile) {
        if (ra.isEmpty() || username.isEmpty()) {
            startTitleFill(batch,refresh,profile);
            return;
        }
        int supported=0;
        for (Scrape row : batch.values()) if (RaCatalogue.console(row.system)>0) supported++;
        if (supported==0) {
            startTitleFill(batch,refresh,profile);
            return;
        }
        int version=libraryVersion, token=generation;
        show(new ConsoleDialog.Builder(a).setTitle("Choose a match method")
            .setMessage("By system  ·  "+supported+" of "+batch.size()+" games\n"
                +"Get RetroAchievements lists and game icons. Check supported cartridges on this device, "
                +"then try unique titles on the same system. Lists are cached for a day.\n\n"
                +"By title  ·  Search Steam and connected services for names and cover art.")
            .setPositiveButton("By system",(d,w)->{
                if (!busy && canReplace(profile,version,token)) startCatalogue(batch,refresh,profile);
            })
            .setNeutralButton("By title",(d,w)->{
                if (!busy && canReplace(profile,version,token)) startTitleFill(batch,refresh,profile);
            })
            .setNegativeButton("Cancel",null));
    }

    private void startCatalogue(Map<String,Scrape> batch,boolean refresh,Object profile) {
        int ticket=++generation;
        CatalogueJob job=new CatalogueJob(ticket,profile,refresh,ra);
        busy=filling=true;
        beginScrape(ticket,batch.size(),"By system");
        activeScrape=worker.submit(()->job.run(batch));
    }

    private void cancelFill(int ticket) {
        if (ticket==generation) stopFill("Scrape stopped. Completed results are kept.");
    }

    // Process a single console at a time. Never send a local name, path,
    // identifier or fingerprint to the catalogue service.
    private final class CatalogueJob {
        final int ticket;
        final Object profile;
        final boolean refresh;
        final String apiKey;
        int matched, complete, byHash, icons, failed, cached, consecutive, scanned;
        long nextNetwork;

        CatalogueJob(int ticket,Object profile,boolean refresh,String apiKey) {
            this.ticket=ticket;
            this.profile=profile;
            this.refresh=refresh;
            this.apiKey=apiKey;
        }

        boolean current() {
            return ticket==generation && profile==storage.profileIdentity()
                    && !Thread.currentThread().isInterrupted();
        }

        boolean active() {
            return current() && scrape.proceed(ticket) && current();
        }

        void pace(int delay) throws IOException {
            long wait=nextNetwork-android.os.SystemClock.elapsedRealtime();
            if (wait>0) android.os.SystemClock.sleep(wait);
            if (!active()) throw new IOException();
            nextNetwork=android.os.SystemClock.elapsedRealtime()+delay;
        }

        RaCatalogue decode(int console,byte[] data) throws Exception {
            JSONArray list=new JSONArray(new String(data,StandardCharsets.UTF_8));
            RaCatalogue result=RaCatalogue.parse(console,list);
            if (result.isEmpty()) throw new IOException();
            return result;
        }

        RaCatalogue open(int console,boolean hashes) throws Exception {
            byte[] saved=CatalogueCache.read(a.getCacheDir(),console,hashes);
            if (saved!=null) {
                try {
                    RaCatalogue list=decode(console,saved);
                    cached++;
                    return list;
                } catch (Exception invalid) { /* Replace corrupt data only after validation. */ }
            }
            pace(1100);
            String url="https://retroachievements.org/API/API_GetGameList.php?i="+console+
                    (hashes?"&h=1":"")+"&y="+Uri.encode(apiKey);
            byte[] raw=fetch(url,null,8*1024*1024);
            if (!active()) throw new IOException();
            RaCatalogue result=decode(console,raw);
            if (active()) CatalogueCache.save(a.getCacheDir(),console,hashes,raw);
            return result;
        }

        private void oneSystem(int console,java.util.List<Scrape> rows) throws Exception {
            boolean hashes=false;
            for (Scrape row : rows) {
                if (storage.romUri(row.id)!=null) { hashes=true; break; }
            }
            RaCatalogue catalogue=open(console,hashes);
            Map<Long,Lookup> groups=new java.util.LinkedHashMap<>();
            Map<Long,RaCatalogue.Hit> hits=new HashMap<>();
            java.util.Set<String> fileHits=new java.util.HashSet<>();
            for (Scrape row : rows) {
                if (!active()) return;
                String uri=storage.romUri(row.id);
                String fingerprint=uri==null ? "" : RomFingerprint.read(a,storage,row.id,row.system,uri,this::current);
                RaCatalogue.Hit hit=catalogue.resolve(fingerprint,row.title);
                if (hit==null) { scrapeProgress(ticket,++scanned,matched); continue; }
                if (hit.byHash) fileHits.add(row.id);
                hits.put(hit.id,hit);
                groups.computeIfAbsent(hit.id,k->new Lookup()).add(row);
            }
            for (Map.Entry<Long,Lookup> entry : groups.entrySet()) {
                if (!active()) return;
                RaCatalogue.Hit hit=hits.get(entry.getKey());
                Lookup group=entry.getValue();
                Match match=new Match();
                match.record("RetroAchievements",hit.title,hit.id,group.request.id,0);
                byte[] image=null;
                if (group.request.art && !hit.icon.isEmpty()) {
                    try {
                        pace(650);
                        image=coverBytes("https://media.retroachievements.org"+hit.icon);
                        consecutive=0;
                    } catch (IOException unavailable) {
                        if (unavailable instanceof ServiceError && unavailable.getMessage().startsWith("Rate limit"))
                            throw unavailable;
                        failed++;
                        if (++consecutive>=5) throw new ServiceError("Repeated image errors. Retry later.");
                    }
                }
                for (Scrape row : group.members) {
                    if (!active()) return;
                    // Merely identifying a title may deliver no requested data.
                    if (!(row.art && image!=null) && !(row.metadata && match.metadata!=null)) {
                        scrapeProgress(ticket,++scanned,matched);
                        continue;
                    }
                    if (row.art && image!=null) icons++;
                    if ((!row.art || image!=null) && (!row.metadata || match.metadata!=null)) complete++;
                    if (fileHits.contains(row.id)) byHash++;
                    matched++;
                    publish(row,match,image,refresh,ticket,profile);
                    scrapeProgress(ticket,++scanned,matched);
                }
            }
        }

        void run(Map<String,Scrape> batch) {
            String note="";
            try {
                Map<Integer,java.util.List<Scrape>> systems=new java.util.LinkedHashMap<>();
                for (Scrape row : batch.values()) {
                    int console=RaCatalogue.console(row.system);
                    if (console>0) systems.computeIfAbsent(console,k->new java.util.ArrayList<>()).add(row);
                    else scanned++;
                }
                int errors=0;
                for (Map.Entry<Integer,java.util.List<Scrape>> entry : systems.entrySet()) {
                    if (!active()) return;
                    try {
                        oneSystem(entry.getKey(),entry.getValue());
                        errors=0;
                    } catch (ServiceError problem) {
                        note=problem.getMessage();
                        break;
                    } catch (Exception offline) {
                        failed++;
                        if (++errors>=3) { note="Lists unavailable. Retry later."; break; }
                    }
                }
            } finally {
                String result=matched+" matched   ·   "+byHash+" by file\n"
                        +icons+" icons queued   ·   "+(batch.size()-complete)+" left to fill\n"
                        +cached+" cached "+(cached==1?"list":"lists")
                        +(failed>0?"   ·   "+failed+(failed==1?" error":" errors"):"")
                        +(note.isEmpty()?"":"\n"+note);
                a.runOnUiThread(()->reportFill(ticket,profile,"By system",result));
            }
        }
    }


    private void startTitleFill(Map<String,Scrape> batch,boolean refresh,Object profile) {
        final int ticket=++generation;
        final String token=grid,user=username,apiKey=ra;
        busy=filling=true;
        final String order=sourceOrder;
        beginScrape(ticket,batch.size(),"By title");
        activeScrape=worker.submit(()->{
            try {
                int queued=0,index=0,errors=0,consecutive=0,metadata=0,matched=0,complete=0,searches=0;
                JSONArray recent=null;
                boolean recentFetched=false;
                String problem="";
                boolean gridDenied=false;
                long nextRequest = 0;
                groups: for (Lookup group : plan(batch.values())) {
                    Scrape task = group.request;
                    if(ticket!=generation || profile!=storage.profileIdentity())return;
                    if(!scrape.proceed(ticket))return;
                    searches++;
                    Match match=new Match();
                    byte[] result=null;
                    boolean failed=false;
                    long wait = nextRequest - android.os.SystemClock.elapsedRealtime();
                    if (wait > 0) android.os.SystemClock.sleep(wait);
                    nextRequest = android.os.SystemClock.elapsedRealtime() + 650;
                    if(ticket!=generation || profile!=storage.profileIdentity())return;
                    for(int i=0;i<order.length();i++) {
                        if(result!=null || (!task.art && match.metadata!=null)) break;
                        if(!scrape.proceed(ticket) || ticket!=generation || profile!=storage.profileIdentity())return;
                        char source=order.charAt(i);
                        try {
                            if(source=='g') {
                                if(!token.isEmpty() && !gridDenied) result=matchCover(task,token,ticket,match);
                            } else if(source=='r') {
                                if(user.isEmpty() || apiKey.isEmpty() || RaCatalogue.console(task.system)<=0) continue;
                                if(!recentFetched) {
                                    recentFetched=true;
                                    recent=recentArt(user,apiKey);
                                }
                                if(recent!=null && scrape.proceed(ticket)) result=fallback(task,recent,ticket,match);
                            } else result=fallback(task,null,ticket,match);
                        } catch(ServiceError e) {
                            if(source=='g' && e.gridAccessDenied)gridDenied=true;
                            if(e.getMessage().startsWith("Rate limit")){problem=e.getMessage();break groups;}
                            if(!"No matching result".equals(e.getMessage()))failed=true;
                        } catch(Exception e){failed=true;}
                    }
                    if(failed)errors++;
                    consecutive=failed&&result==null&&match.metadata==null?consecutive+1:0;
                    if(consecutive>=5){problem="Repeated network errors. Retry later.";break;}
                    if(ticket!=generation || profile!=storage.profileIdentity())return;
                    for (Scrape row : group.members) {
                        if (ticket != generation || profile != storage.profileIdentity()) return;
                        if ((row.art && result!=null) || (row.metadata && match.metadata!=null)) matched++;
                        if ((!row.art || result!=null) && (!row.metadata || match.metadata!=null)) complete++;
                        if (row.art && result != null) queued++;
                        if (row.metadata && match.metadata != null) metadata++;
                        publish(row,match,result,refresh,ticket,profile);
                    }
                    index+=group.members.size();
                    scrapeProgress(ticket,index,matched);
                }
                String message=matched+" matched   ·   "+(batch.size()-complete)+" left to fill\n"
                        +metadata+" title updates   ·   "+queued+" covers queued\n"
                        +searches+(searches==1?" title search":" title searches")
                        +(errors>0?"   ·   "+errors+(errors==1?" error":" errors"):"")
                        +(gridDenied?"\nSteamGridDB denied access. Check Service keys. Other sources stayed active.":"")
                        +(problem.isEmpty()?"":"\n"+problem);
                a.runOnUiThread(()->reportFill(ticket,profile,"By title",message));
            } catch (RuntimeException interrupted) {
                a.runOnUiThread(()->reportFill(ticket,profile,"By title",
                        "Search interrupted. Try Missing only to resume."));
            }
        });
    }

    private byte[] matchCover(Scrape task,String token,int ticket,Match match) throws Exception {
        JSONArray games=json(GRID+"search/autocomplete/"+Uri.encode(task.title),token).getJSONArray("data");
        JSONObject game=exact(games,task.title,"name");
        if(game==null || ticket!=generation)return null;
        long sourceId=game.optLong("id",-1);
        if(sourceId<=0 || ticket!=generation)return null;
        match.record("SteamGridDB",text(game,"name"),sourceId,task.id,game.optLong("release_date",0));
        if(!task.art || ticket!=generation)return null;
        JSONArray art=json(GRID+"grids/game/"+sourceId+"?types=static&nsfw=false&epilepsy=false&humor=false",token).getJSONArray("data");
        String url = cartridgeGrid(art);
        if (url.isEmpty() || ticket!=generation) return null;
        Bitmap image=downloadImage(url,1024);
        try { return jpeg(image); }
        finally { image.recycle(); }
    }

    private static int sampleSize(int side, int maxSide) {
        int sample = 1;
        while (side / sample > maxSide) sample *= 2;
        return sample;
    }

    // Rank on metadata alone. Request a single image, preserving provider
    // order on equal fits. The decoder also shrinks oversize grids by powers of two.
    private static String cartridgeGrid(JSONArray art) {
        String url = "";
        int bestScore = 0, bestPixels = Integer.MAX_VALUE;
        for (int i = 0; i < art.length(); i++) {
            JSONObject asset = art.optJSONObject(i);
            if (asset == null || !safeCover(asset)) continue;
            int w = asset.optInt("width"), h = asset.optInt("height");
            if (w <= 0 || w > h || h > 4096 || h > 2 * w) continue;
            // Prefer detail up to the cartridge target, then a square crop,
            // then the smallest source image that meets both requirements.
            int detail = Math.min(512, w / sampleSize(h, 1024));
            int score = 2 * detail + (w == h ? 1 : 0);
            if (score > bestScore || (score == bestScore && w * h < bestPixels)) {
                url = asset.optString("url", "");
                bestScore = score;
                bestPixels = w * h;
                if (w == 512 && h == 512) break;
            }
        }
        return url;
    }

    private static boolean safeCover(JSONObject entry) {
        String url=entry.optString("url","");
        return !entry.optBoolean("nsfw") && !entry.optBoolean("epilepsy") && !entry.optBoolean("humor") &&
            (url.startsWith("https://cdn2.steamgriddb.com/") || url.startsWith("https://cdn.steamgriddb.com/"));
    }

    private void search(String id, String title) {
        if (grid.isEmpty()) { status("SteamGridDB key required"); return; }
        String q = title.trim();
        if (q.isEmpty() || q.equals(".") || q.equals("..")) { status("Enter a game title"); return; }
        final String token = grid;
        request("Finding games…", () -> {
            JSONArray games = json(GRID + "search/autocomplete/" + Uri.encode(q),token).getJSONArray("data");
            int count = Math.min(games.length(), 12);
            if (count == 0) return () -> {
                status("No matches. Try a shorter title.");
            };
            String[] options = new String[count];
            long[] ids = new long[count];
            for (int i=0; i<count; i++) {
                JSONObject g = games.getJSONObject(i);
                ids[i] = g.getLong("id");
                options[i] = g.getString("name") + "  ·  #" + ids[i];
            }
            return () -> show(new ConsoleDialog.Builder(a).setTitle("Choose game")
                .setItems(options, (dlg,index) -> formats(id,ids[index],q))
                .setNegativeButton("Cancel", null));
        });
    }

    private void formats(String id,long game,String term) {
        String[] names={"Square cartridge · 512 × 512","Portrait cover · 600 × 900",
            "All cover sizes","Wide hero · set as wallpaper"};
        show(new ConsoleDialog.Builder(a).setTitle("Artwork format")
            .setItems(names,(d,i)->covers(id,game,term,i))
            .setNeutralButton("Game list",(d,w)->search(id,term))
            .setNegativeButton("Cancel",null));
    }

    private void covers(String id, long game, String term, int format) {
        final String token=grid,user=username,apiKey=ra;
        boolean hero=format==3;
        String endpoint=hero?"heroes/game/":"grids/game/";
        String size=format==0?"&dimensions=512x512":format==1?"&dimensions=600x900":"";
        request("Finding static artwork…", () -> {
            JSONArray list = json(GRID + endpoint + game +
                "?types=static&nsfw=false&epilepsy=false&humor=false"+size,token).getJSONArray("data");
            java.util.ArrayList<String> urls = new java.util.ArrayList<>();
            for (int i=0; i<list.length() && urls.size()<10; i++) {
                JSONObject entry = list.getJSONObject(i);
                String url = entry.optString("url","");
                if (!safeCover(entry)) continue;
                urls.add(url);
            }
            if (urls.isEmpty()) return () -> {
                status("No results in this format. Try all cover sizes.");
                formats(id,game,term);
            };
            return () -> preview(hero?"wallpaper":id, urls, 0);
        });
    }

    private static Bitmap downloadImage(String url,int maxSide) throws IOException {
        byte[] bytes = fetch(url, null, 5 * 1024 * 1024);
        BitmapFactory.Options bounds = new BitmapFactory.Options();
        bounds.inJustDecodeBounds = true;
        BitmapFactory.decodeByteArray(bytes,0,bytes.length,bounds);
        int side = Math.max(bounds.outWidth, bounds.outHeight);
        if (side < 1 || side > 4096) throw new IOException();
        bounds.inJustDecodeBounds = false;
        bounds.inSampleSize = sampleSize(side, maxSide);
        Bitmap image = BitmapFactory.decodeByteArray(bytes,0,bytes.length,bounds);
        if (image == null) throw new IOException();
        return image;
    }

    private static byte[] jpeg(Bitmap image) throws IOException {
        ByteArrayOutputStream output = new ByteArrayOutputStream();
        if (!image.compress(Bitmap.CompressFormat.JPEG, 90, output)) throw new IOException();
        return output.toByteArray();
    }

    private void preview(String id, java.util.List<String> urls, int index) {
        boolean hero="wallpaper".equals(id);
        Object profile=storage.profileIdentity();
        if(profile==null){status("Open a profile first.");return;}
        int version=libraryVersion;
        int ticket=generation;
        request("Downloading artwork…", () -> {
            Bitmap image=downloadImage(urls.get(index),hero?1920:1024);
            byte[] jpeg=jpeg(image);
            Bitmap current=storage.art(id);
            return () -> {
                if(!canReplace(profile,version,ticket))return;
                ConsoleDialog.Builder popup=new ConsoleDialog.Builder(a)
                    .setView(local.compare(current,image))
                    .setTitle((hero?"Wallpaper ":"Cover ") + (index+1) + " of " + urls.size())
                    .setPositiveButton(hero?"Set wallpaper":"Use cover",(d,w) -> {
                        if(canReplace(profile,version,ticket))storage.saveArt(id,jpeg);
                    })
                    .setNegativeButton("Cancel",null);
                if(urls.size()>1)popup.setNeutralButton("Next",(d,w) -> {
                    if(canReplace(profile,version,ticket))preview(id,urls,(index+1)%urls.size());
                });
                show(popup);
                if(dialog!=null)dialog.focusCancel();
            };
        });
    }

    private boolean canReplace(Object profile,int version,int ticket){
        if(ticket!=generation || profile!=storage.profileIdentity())return false;
        if(version==libraryVersion)return true;
        status("Library changed. Reopen cover search.");
        return false;
    }

    private interface Job { Runnable execute() throws Exception; }
    private void request(String message, Job job) {
        if (busy) { status("Wait for the current request"); return; }
        busy = true;
        int ticket = generation;
        status(message);
        worker.execute(() -> {
            if (ticket != generation) return;
            Runnable result;
            try { result = job.execute(); }
            catch (ServiceError e) { result = () -> status(e.getMessage()); }
            catch (Exception e) { result = () -> status("Service unavailable. Check network, keys and title."); }
            Runnable update = result;
            a.runOnUiThread(() -> {
                if (ticket != generation) return;
                busy = false;
                if (!worker.isShutdown() && !a.isFinishing() && !a.isDestroyed()) update.run();
            });
        });
    }

    private static final class ServiceError extends IOException {
        final boolean gridAccessDenied;
        ServiceError(String message) { this(message,false); }
        ServiceError(String message,boolean gridAccessDenied) {
            super(message);
            this.gridAccessDenied=gridAccessDenied;
        }
    }

    private static JSONObject json(String url, String token) throws Exception {
        return new JSONObject(new String(fetch(url,token,1024*1024),StandardCharsets.UTF_8));
    }

    private static byte[] fetch(String url, String token, int limit) throws IOException {
        if (Thread.currentThread().isInterrupted()) throw new java.io.InterruptedIOException();
        HttpsURLConnection c = (HttpsURLConnection)new URL(url).openConnection();
        try {
            c.setInstanceFollowRedirects(false);
            c.setUseCaches(false);
            c.setConnectTimeout(8000);
            c.setReadTimeout(10000);
            c.setRequestProperty("User-Agent","Cartigan/8 Android");
            if (token != null) c.setRequestProperty("Authorization","Bearer " + token);
            if (Thread.currentThread().isInterrupted()) throw new java.io.InterruptedIOException();
            int code = c.getResponseCode();
            if (code == 401 || code == 403) {
                // A rejected CDN image is not a rejected provider credential.
                boolean denied = token != null && !token.isEmpty() && url.startsWith(GRID);
                throw new ServiceError("Access denied. Check your service key.",denied);
            }
            if (code == 429) throw new ServiceError("Rate limit reached. Try again later.");
            if (code == 404) throw new ServiceError("No matching result");
            if (code != 200 || c.getContentLengthLong() > limit) throw new IOException();
            try (InputStream in = c.getInputStream(); ByteArrayOutputStream out = new ByteArrayOutputStream()) {
                byte[] buf = new byte[8192];
                for (int n; (n = in.read(buf)) != -1;) {
                    if (out.size()+n > limit || Thread.currentThread().isInterrupted()) throw new IOException();
                    out.write(buf,0,n);
                }
                return out.toByteArray();
            }
        } finally { c.disconnect(); }
    }

    // UI thread only. A new session can queue work behind an in-flight call.
    // Its busy flag belongs to this generation, never to an older callback.
    private void invalidateRequests() {
        generation++;
        if (scrape.stop()) sendScrape();
        if (activeScrape!=null) activeScrape.cancel(true);
        activeScrape=null;
        busy = filling = false;
    }

    private void clear() {
        invalidateRequests();
        keyRequest++;
        artworkConfigured = false;
        grid = username = ra = "";
        if (keyForm != null) keyForm.dismiss();
        keyForm = null;
        if (dialog != null) dialog.dismiss();
        dialog = null;
    }

    void close() {
        local.close();
        clear();
        worker.shutdownNow();
    }
}

/** Local artwork import. Only temporary read access to user-selected documents. */
final class LocalArt {
    private static final int PICK_COVER=6431;
    private final Activity host;
    private final Storage storage;
    private final BiConsumer<String,String> event;
    private final ExecutorService worker=Executors.newSingleThreadExecutor();
    private ConsoleDialog dialog;
    private String target, targetLabel;
    private Object owner;
    private JSONArray titles;
    private volatile int generation;

    LocalArt(Activity host, Storage storage, BiConsumer<String,String> event) {
        this.host=host;
        this.storage=storage;
        this.event=event;
    }

    private void status(String text) { event.accept("status",text); }

    void run(String action,String id,String title) {
        if ("localArt".equals(action) && id!=null && !id.isEmpty()) pick(id,title,null);
    }

    void fill(JSONArray games) {
        if (games==null || games.length()==0) { status("Choose a game folder first."); return; }
        pick(null,null,games);
    }

    private void pick(String id,String title,JSONArray games) {
        libraryChanged();
        owner=storage.profileIdentity();
        if (owner==null) { status("Open a profile first."); return; }
        target=id;
        targetLabel=title;
        titles=games;
        Intent intent=new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
            .setType("image/*").putExtra(Intent.EXTRA_ALLOW_MULTIPLE,games!=null)
            .putExtra(Intent.EXTRA_LOCAL_ONLY,true).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        try { host.startActivityForResult(intent,PICK_COVER); }
        catch (RuntimeException failed) { libraryChanged(); status("Image picker unavailable."); }
    }

    boolean result(int code,int result,Intent data) {
        if (code!=PICK_COVER) return false;
        String id=target, label=targetLabel;
        Object profile=owner;
        owner=null;
        targetLabel=null;
        JSONArray games=titles;
        target=null;
        titles=null;
        if (result!=Activity.RESULT_OK || data==null) return true;
        if (profile!=storage.profileIdentity() || (id==null && games==null)) { status("Library changed. Select artwork again."); return true; }
        LinkedHashSet<Uri> files=new LinkedHashSet<>();
        if (data.getData()!=null) files.add(data.getData());
        ClipData clip=data.getClipData();
        if (clip!=null) for (int i=0;i<clip.getItemCount();i++) files.add(clip.getItemAt(i).getUri());
        files.removeIf(uri->uri==null || !"content".equals(uri.getScheme()));
        if (files.isEmpty()) { status("Choose local image files."); return true; }
        int ticket=++generation;
        dialog=new ConsoleDialog.Builder(host).setTitle("Local artwork").setMessage("Reading filenames…")
            .setNegativeButton("Stop",(d,w)->libraryChanged()).setOnCancelListener(d->libraryChanged()).show();
        worker.execute(()->{
            try {
                if (games!=null) batch(ticket,profile,games,files);
                else preview(ticket,profile,id,label,files.iterator().next());
            } catch (Exception failure) {
                post(ticket,()->{dismiss();status("Cannot read image. Choose a local image up to 12 MiB.");});
            }
        });
        return true;
    }

    private static final Pattern LOCAL_TAGS = Pattern.compile(
            "(?:\\s*(?:\\((?:usa|europe|japan|world|rev [a-z0-9.]+|en(?:,[a-z]{2})*)\\)|\\[!\\]))+$");
    private static final Pattern SEPARATORS = Pattern.compile("[^\\p{L}\\p{N}\\p{M}+]+");
    private static final Pattern PLUS = Pattern.compile(" *\\+ *");
    private static final Pattern HAS_TITLE = Pattern.compile("[\\p{L}\\p{N}]");

    private static String key(String title) {
        if (title == null || title.length() > 512) return "";
        String name = Normalizer.normalize(title, Normalizer.Form.NFKC).toLowerCase(Locale.ROOT).trim();
        name = LOCAL_TAGS.matcher(name).replaceFirst("");
        if (!HAS_TITLE.matcher(name).find()) return "";
        // A plus can distinguish an edition. Combining marks can distinguish
        // words. Keep both, even when a folder contains just one candidate.
        name = SEPARATORS.matcher(name).replaceAll(" ").trim();
        return PLUS.matcher(name).replaceAll("+");
    }

    private String filename(Uri uri) {
        try (Cursor c=host.getContentResolver().query(uri,new String[]{OpenableColumns.DISPLAY_NAME},null,null,null)) {
            if (c==null || !c.moveToFirst() || c.isNull(0)) return "";
            String name=c.getString(0);
            int split=name.lastIndexOf('.');
            return key(split>0 ? name.substring(0,split) : name);
        } catch (RuntimeException unreadable) { return ""; }
    }

    private void batch(int ticket,Object profile,JSONArray games,LinkedHashSet<Uri> files) {
        // Keep only names from the chosen images. A second file with the
        // same normalized name is ambiguous, regardless of picker order.
        Map<String,Uri> images = new HashMap<>();
        for (Uri uri : files) {
            if (ticket != generation) return;
            String name = filename(uri);
            if (!name.isEmpty()) images.put(name, images.containsKey(name) ? null : uri);
        }
        // Always finish the ROM list before applying anything. A duplicate
        // on the last row can invalidate a match from the very first row.
        Map<String,String> matches = new HashMap<>();
        for (int i = 0; i < games.length(); i++) {
            if (ticket != generation) return;
            JSONObject game = games.optJSONObject(i);
            if (game == null) continue;
            String id = game.optString("id", "");
            if (!id.startsWith("rom-")) continue;
            String name = key(game.optString("title", ""));
            if (images.get(name) != null)
                matches.merge(name, id, (a, b) -> a.equals(b) ? a : "");
        }
        Map<String,Uri> unique = new HashMap<>();
        for (Map.Entry<String,String> entry : matches.entrySet()) {
            if (ticket != generation) return;
            String id = entry.getValue();
            if (!id.isEmpty()) unique.put(id, unique.containsKey(id) ? null : images.get(entry.getKey()));
        }
        int count=0,seen=0;
        for (Map.Entry<String,Uri> entry:unique.entrySet()) {
            if (ticket!=generation) return;
            String id=entry.getKey();
            int index=++seen;
            post(ticket,()->dialog.setMessage("Checking "+index+" of "+unique.size()+" matches"));
            if (entry.getValue()==null || storage.hasArt(id)) continue;
            try {
                Bitmap image=read(entry.getValue());
                byte[] bytes;
                try { bytes=encode(image); } finally { image.recycle(); }
                if (ticket!=generation) return;
                post(ticket,()->storage.saveArt(id,bytes,profile,false));
                count++;
            } catch (IOException | RuntimeException unsupported) { /* Continue with the next image. */ }
        }
        String summary=count+" covers queued · "+(files.size()-count)+" skipped";
        post(ticket,()->{dismiss();status(summary);});
    }

    private Bitmap read(Uri uri) throws IOException {
        try (InputStream stream=host.getContentResolver().openInputStream(uri);
             ByteArrayOutputStream out=new ByteArrayOutputStream()) {
            if (stream==null) throw new IOException();
            byte[] chunk=new byte[8192];
            for (int n;(n=stream.read(chunk))!=-1;) {
                if (out.size()+n>12*1024*1024) throw new IOException();
                out.write(chunk,0,n);
            }
            return ImageDecoder.decodeBitmap(ImageDecoder.createSource(ByteBuffer.wrap(out.toByteArray())),
                (decoder,info,source)->{
                    int w=info.getSize().getWidth(),h=info.getSize().getHeight();
                    float scale=Math.min(1f,960f/Math.max(w,h));
                    decoder.setTargetSize(Math.max(1,Math.round(w*scale)),Math.max(1,Math.round(h*scale)));
                    decoder.setAllocator(ImageDecoder.ALLOCATOR_SOFTWARE);
                });
        }
    }

    private byte[] encode(Bitmap image) throws IOException {
        ByteArrayOutputStream out=new ByteArrayOutputStream();
        if (!image.compress(Bitmap.CompressFormat.PNG,100,out)) throw new IOException();
        return out.toByteArray();
    }

    private void preview(int ticket,Object profile,String id,String label,Uri uri) throws IOException {
        Bitmap image=read(uri);
        byte[] bytes=encode(image);
        if (ticket!=generation) return;
        Bitmap current=storage.art(id);
        post(ticket,()->{
            dismiss();
            if (profile!=storage.profileIdentity()) return;
            LinearLayout pair=compare(current,image);
            dialog=new ConsoleDialog.Builder(host).setTitle(current==null?"Use this cover?":"Replace cover?")
                .setMessage(label).setView(pair)
                .setNegativeButton("Cancel",null)
                .setPositiveButton("Use cover",(d,w)->{
                    if (ticket!=generation || profile!=storage.profileIdentity()) return;
                    generation++;
                    storage.saveArt(id,bytes);
                }).show();
            dialog.focusCancel();
            dialog.setOnDismissListener(d->{if(dialog==d)dialog=null;});
        });
    }

    LinearLayout compare(Bitmap current,Bitmap image) {
        LinearLayout pair=new LinearLayout(host);
        if(current!=null)addCover(pair,current,"Current");
        addCover(pair,image,current==null?"Selected":"New");
        return pair;
    }

    private void addCover(LinearLayout pair,Bitmap image,String label) {
        android.util.DisplayMetrics metrics=host.getResources().getDisplayMetrics();
        int gap=Math.round(4*metrics.density);
        LinearLayout stack=new LinearLayout(host);
        stack.setOrientation(LinearLayout.VERTICAL);
        GradientDrawable frame=new GradientDrawable();
        frame.setColor(0xff19364a);
        frame.setCornerRadius(gap*3);
        stack.setBackground(frame);
        stack.setPadding(gap,gap,gap,gap);
        ImageView art=new ImageView(host);
        art.setScaleType(ImageView.ScaleType.FIT_CENTER);
        art.setImageBitmap(image);
        stack.addView(art,-1,Math.min(metrics.heightPixels/3,Math.round(220*metrics.density)));
        TextView caption=new TextView(host);
        caption.setText(label);
        caption.setTextColor(0xfff6fdfd);
        caption.setGravity(android.view.Gravity.CENTER);
        caption.setTextSize(14);
        caption.setPadding(0,gap,0,0);
        stack.addView(caption,-1,-2);
        LinearLayout.LayoutParams slot=new LinearLayout.LayoutParams(0,-2,1f);
        slot.setMargins(gap,gap,gap,gap);
        pair.addView(stack,slot);
    }

    private void post(int ticket,Runnable action) {
        host.runOnUiThread(()->{
            if (ticket==generation && !host.isFinishing() && !host.isDestroyed()) action.run();
        });
    }
    private void dismiss() { if (dialog!=null) dialog.dismiss(); dialog=null; }
    void libraryChanged() { generation++;target=null;targetLabel=null;owner=null;titles=null;dismiss(); }
    void close() { libraryChanged();worker.shutdownNow(); }
}

package dev.thor.cartigan;

import android.app.ActivityOptions;
import android.app.Notification;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.ComponentName;
import android.content.Context;
import android.content.pm.PackageManager;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.service.notification.NotificationListenerService;
import android.service.notification.StatusBarNotification;
import android.text.format.DateFormat;
import java.util.ArrayList;
import java.util.Date;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * Other apps' notifications, once the player turned this on in Android's settings. They go to the
 * screen and nowhere else: nothing here saves, logs or sends them.
 */
public final class Notices extends NotificationListenerService {
    private static final int MOST = 60, LONGEST = 400;
    private final Handler main = new Handler(Looper.getMainLooper());
    private final Runnable changed = this::send;
    /** These belong to the main thread. */
    private static Notices running;
    private static Runnable settled = () -> { };
    private static Context watcher;
    /** The names of apps, which take a while to look up. */
    private final Map<String, String> labels = new HashMap<>();

    /** Cartigan's window is there and wants to hear about changes. */
    static void watch(Context context, Runnable changed) {
        settled = changed;
        watcher = context;
        if (running != null && allowed(context)) running.send();
        else tell(allowed(context), allowed(context) ? "" : "[]");
        Players.tell();
    }

    /** A newer window may have taken over already. */
    static void unwatch(Context context) {
        if (watcher != context) return;
        settled = () -> { };
        watcher = null;
    }

    /** Something that Cartigan's window shows changed. */
    static void settle() { settled.run(); }

    static ComponentName name(Context context) { return new ComponentName(context, Notices.class); }

    private static boolean allowed(Context context) {
        return context.getSystemService(NotificationManager.class).isNotificationListenerAccessGranted(name(context));
    }

    private static void tell(boolean allowed, String list) {
        Native.notices(allowed, list, Native.now());
        settled.run();
    }

    @Override public void onListenerConnected() {
        running = this;
        labels.clear();
        send();
        Players.start(this);
    }

    @Override public void onListenerDisconnected() {
        if (running == this) running = null;
        main.removeCallbacks(changed);
        Players.stop(this);
        tell(allowed(this), "");
        QuickMenu.noticed();
    }

    @Override public void onDestroy() {
        main.removeCallbacks(changed);
        if (running == this) running = null;
        Players.stop(this);
        super.onDestroy();
    }

    @Override public void onNotificationPosted(StatusBarNotification notice) { soon(); }
    @Override public void onNotificationRemoved(StatusBarNotification notice) { soon(); }

    /** A download can change its notification many times a second. */
    private void soon() {
        if (!main.hasCallbacks(changed)) main.postDelayed(changed, 150);
    }

    /** What the player can read and remove, newest first. */
    private List<StatusBarNotification> all() {
        List<StatusBarNotification> all = new ArrayList<>();
        StatusBarNotification[] active;
        try {
            active = getActiveNotifications();
        } catch (RuntimeException disconnected) {
            return all;
        }
        if (active == null) return all;
        for (StatusBarNotification each : active) {
            boolean summary = (each.getNotification().flags & Notification.FLAG_GROUP_SUMMARY) != 0;
            if (each.isClearable() && !summary && !each.getPackageName().equals(getPackageName())) all.add(each);
        }
        all.sort((a, b) -> Long.compare(b.getPostTime(), a.getPostTime()));
        return all.size() > MOST ? all.subList(0, MOST) : all;
    }

    /** What stands on one notification. Only for the screen, like everything here. */
    record Line(String key, String app, String label, String title, String text, String when, boolean silent, boolean once) {}

    /** What the quick menu shows, newest first, or null while the player doesn't allow it. */
    static List<Line> lines(Context context) {
        if (!allowed(context)) return null;
        return running == null ? List.of() : running.read();
    }

    private List<Line> read() {
        List<Line> list = new ArrayList<>();
        RankingMap rankings = getCurrentRanking();
        for (StatusBarNotification each : all()) {
            // One that can't be read must not hide the others.
            try {
                Bundle extras = each.getNotification().extras;
                String title = text(extras, Notification.EXTRA_TITLE), text = text(extras, Notification.EXTRA_TEXT);
                if (title.isEmpty() && text.isEmpty()) continue;
                list.add(new Line(each.getKey(), each.getPackageName(), label(each.getPackageName()), title, text,
                        DateFormat.getTimeFormat(this).format(new Date(each.getPostTime())), silent(rankings, each.getKey()),
                        (each.getNotification().flags & Notification.FLAG_ONLY_ALERT_ONCE) != 0));
            } catch (RuntimeException unreadable) {
                // Nothing about it is written down.
            }
        }
        return list;
    }

    private void send() {
        JSONArray list = new JSONArray();
        try {
            for (Line line : read()) {
                list.put(new JSONObject().put("key", line.key).put("package", line.app).put("app", line.label)
                        .put("title", line.title).put("text", line.text).put("when", line.when)
                        .put("silent", line.silent).put("once", line.once));
            }
        } catch (JSONException impossible) {
            // Every value is there.
        }
        tell(true, list.toString());
        QuickMenu.noticed();
    }

    /** One line, without control characters. */
    private static String text(Bundle extras, String key) {
        CharSequence text = extras.getCharSequence(key);
        return text == null ? "" : line(text);
    }

    static String line(CharSequence text) {
        String line = text.toString().replaceAll("[\\s\\p{Cntrl}]+", " ").trim();
        if (line.length() <= LONGEST) return line;
        // Never cuts an emoji in half.
        return line.substring(0, Character.isHighSurrogate(line.charAt(LONGEST - 1)) ? LONGEST - 1 : LONGEST);
    }

    String label(String name) {
        String known = labels.get(name);
        if (known != null) return known;
        PackageManager packages = getPackageManager();
        try {
            String label = packages.getApplicationInfo(name, 0).loadLabel(packages).toString();
            labels.put(name, label);
            return label;
        } catch (PackageManager.NameNotFoundException hidden) {
            return name;
        }
    }

    /** Android would not have shown it by itself: a quiet channel, or Do Not Disturb. */
    private static boolean silent(RankingMap rankings, String key) {
        Ranking ranking = new Ranking();
        return rankings != null && rankings.getRanking(key, ranking)
                && (ranking.getImportance() < NotificationManager.IMPORTANCE_DEFAULT || !ranking.matchesInterruptionFilter());
    }

    /** Shows what another app prepared, on this screen. */
    static void open(Context context, PendingIntent intent, int display) throws android.content.IntentSender.SendIntentException {
        ActivityOptions options = ActivityOptions.makeBasic().setLaunchDisplayId(display);
        if (android.os.Build.VERSION.SDK_INT >= 34) {
            options.setPendingIntentBackgroundActivityStartMode(ActivityOptions.MODE_BACKGROUND_ACTIVITY_START_ALLOWED);
        }
        context.startIntentSender(intent.getIntentSender(), null, 0, 0, 0, options.toBundle());
    }

    /** An empty key stands for all of them. Returns whether it worked. */
    static boolean use(Context context, String key, boolean open, int display) {
        if (running == null) return false;
        try {
            if (key.isEmpty()) {
                for (StatusBarNotification each : running.all()) running.cancelNotification(each.getKey());
                return true;
            }
            for (StatusBarNotification each : open ? running.all() : List.<StatusBarNotification>of()) {
                PendingIntent intent = each.getNotification().contentIntent;
                if (!each.getKey().equals(key)) continue;
                if (intent == null) {
                    running.send();
                    return false;
                }
                open(context, intent, display);
                // Some stay until their app removes them.
                if ((each.getNotification().flags & Notification.FLAG_AUTO_CANCEL) == 0) {
                    running.send();
                    return true;
                }
            }
            running.cancelNotification(key);
            return true;
        } catch (android.content.IntentSender.SendIntentException | RuntimeException gone) {
            running.soon();
            return false;
        }
    }
}

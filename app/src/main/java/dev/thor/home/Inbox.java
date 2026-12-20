package dev.thor.home;

import android.app.Activity;
import android.app.Dialog;
import android.widget.Button;
import android.app.KeyguardManager;
import android.app.Notification;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.ComponentName;
import android.content.Intent;
import android.graphics.Color;
import android.graphics.drawable.GradientDrawable;
import android.os.Bundle;
import android.os.Process;
import android.provider.Settings;
import android.service.notification.NotificationListenerService;
import android.service.notification.StatusBarNotification;
import android.text.TextUtils;
import android.text.format.DateUtils;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowManager;
import android.widget.ArrayAdapter;
import android.widget.LinearLayout;
import android.widget.ListView;
import android.widget.TextView;
import android.widget.Toast;
import java.lang.ref.WeakReference;
import java.util.Arrays;
import java.util.concurrent.Executor;
import java.util.function.IntConsumer;

/**
 * Native only. No notification content enters the launcher profile, JavaScript,
 * logs or network. Android dispatches listener callbacks on the main thread.
 */
public final class Inbox extends NotificationListenerService {
    private static WeakReference<Inbox> listener = new WeakReference<>(null);
    private static WeakReference<Panel> current = new WeakReference<>(null);

    @Override public void onListenerConnected() {
        listener = new WeakReference<>(this);
        changed();
    }
    @Override public void onListenerDisconnected() {
        if (listener.get() == this) {
            listener.clear();
            changed();
        }
    }
    @Override public void onDestroy() {
        onListenerDisconnected();
        super.onDestroy();
    }
    @Override public void onNotificationPosted(StatusBarNotification item) { changed(); }
    @Override public void onNotificationRemoved(StatusBarNotification item) { changed(); }

    private static void changed() {
        Panel panel = current.get();
        if (panel != null) panel.schedule();
        if (watch != null) watch.schedule();
    }

    // Main thread only. The handheld panel owns this subscription until close,
    // dock or pause. Never pass notification objects, identities or text to it.
    private static CountWatch watch;

    static void watchCount(Activity host, Executor worker, IntConsumer callback) {
        if (watch != null) stopCount(watch.host);
        watch = new CountWatch(host, worker, callback);
        watch.run();
    }

    static void stopCount(Activity host) {
        if (watch == null || watch.host != host) return;
        CountWatch previous = watch;
        watch = null;
        previous.revision++;
        previous.handler.removeCallbacks(previous);
    }

    private static final class CountWatch implements Runnable {
        final Activity host;
        final Executor worker;
        final IntConsumer callback;
        final android.os.Handler handler = new android.os.Handler(android.os.Looper.getMainLooper());
        boolean queued;
        volatile long revision;

        CountWatch(Activity host, Executor worker, IntConsumer callback) {
            this.host = host;
            this.worker = worker;
            this.callback = callback;
        }
        void schedule() {
            revision++;
            if (!queued) queued = handler.postDelayed(this, 120);
        }
        @Override public void run() {
            queued = false;
            if (watch != this) return;
            if (host.isFinishing() || host.isDestroyed()) {
                stopCount(host);
                return;
            }
            Inbox service = listener.get();
            if (service == null) {
                callback.accept(-1);
                return;
            }
            // Never block the panel's opening frame on Android's notification
            // list. Only the integer crosses back to the active subscription.
            long request = revision;
            worker.execute(() -> {
                if (revision != request) return;
                int count = readCount(service);
                handler.post(() -> {
                    if (watch == this && revision == request && listener.get() == service &&
                            !host.isFinishing() && !host.isDestroyed())
                        callback.accept(count);
                });
            });
        }
        private int readCount(Inbox service) {
            try {
                if (locked(host) || !allowed(host)) return -1;
                StatusBarNotification[] items = service.getActiveNotifications();
                if (items == null) return -1;
                int count = 0;
                for (StatusBarNotification item : items)
                    if (Process.myUserHandle().equals(item.getUser())) count++;
                return count;
            } catch (RuntimeException unavailable) {
                return -1;
            }
        }
    }
    static void show(Activity host) {
        if (host.isDestroyed() || host.isFinishing() || locked(host)) return;
        Panel old = current.get();
        if (old != null) old.dialog.dismiss();
        Panel panel = new Panel(host);
        current = new WeakReference<>(panel);
        panel.dialog.show();
        panel.refresh();
    }
    static void close(Activity host) {
        Panel panel = current.get();
        if (panel != null && panel.host == host) panel.dialog.dismiss();
    }
    private static boolean locked(Activity host) {
        KeyguardManager keyguard = host.getSystemService(KeyguardManager.class);
        return keyguard == null || keyguard.isDeviceLocked() || keyguard.isKeyguardLocked();
    }
    private static boolean allowed(Activity host) {
        return host.getSystemService(NotificationManager.class)
                .isNotificationListenerAccessGranted(new ComponentName(host, Inbox.class));
    }
    private static String text(Bundle extras, String key) {
        if (extras == null) return "";
        try {
            CharSequence value = extras.getCharSequence(key);
            if (value == null) return "";
            // Drop any spans supplied by another app and bound the amount of text shown.
            String plain = value.toString();
            return plain.length() <= 700 ? plain : plain.substring(0, 700) + "…";
        } catch (RuntimeException malformed) { return ""; }
    }
    private static final class Panel {
        final Activity host;
        final Dialog dialog;
        final ListView list;
        final TextView summary;
        final ArrayAdapter<Row> adapter;
        final Runnable refreshTask = this::refresh;
        ConsoleDialog detail;
        String selectedKey;
        long selectedTime;
        boolean scheduled;

        Panel(Activity activity) {
            host = activity;
            LinearLayout body = new LinearLayout(host);
            body.setOrientation(LinearLayout.VERTICAL);
            body.setBackgroundColor(0xff101f33);
            // The parent console already provides all system shortcuts.
            body.setPadding(dp(20),dp(16),dp(20),dp(12));
            TextView heading = new TextView(host);
            heading.setText("Notifications");
            heading.setTextSize(25);
            heading.setTypeface(android.graphics.Typeface.DEFAULT_BOLD);
            heading.setTextColor(Color.WHITE);
            body.addView(heading);
            summary = new TextView(host);
            summary.setTextColor(0xff84f4d6);
            summary.setTextSize(14);
            summary.setPadding(0,dp(5),0,dp(8));
            body.addView(summary);
            list = new ListView(host);
            list.setSaveEnabled(false);
            list.setBackgroundColor(0xff101f33);
            list.setDivider(new android.graphics.drawable.ColorDrawable(0xff101f33));
            list.setDividerHeight(dp(4));
            list.setSelector(new android.graphics.drawable.ColorDrawable(Color.TRANSPARENT));
            adapter = new ArrayAdapter<Row>(host, android.R.layout.simple_list_item_2) {
                @Override public View getView(int index, View recycled, ViewGroup parent) {
                    View view = recycled == null ? host.getLayoutInflater()
                            .inflate(android.R.layout.simple_list_item_2,parent,false) : recycled;
                    Row row = getItem(index);
                    GradientDrawable bg=new GradientDrawable();
                    bg.setCornerRadius(dp(12));
                    bg.setColor(new android.content.res.ColorStateList(
                        new int[][]{{android.R.attr.state_selected},{android.R.attr.state_pressed},{}},
                        new int[]{0xff12645d,0xff12645d,0xff20344a}));
                    view.setBackground(bg);
                    view.setPadding(dp(12),dp(9),dp(12),dp(9));
                    TextView app = view.findViewById(android.R.id.text1);
                    TextView title = view.findViewById(android.R.id.text2);
                    app.setText(row.label);
                    app.setTextColor(Color.WHITE);
                    title.setText(row.caption);
                    title.setTextColor(0xffbce2ee);
                    title.setSingleLine();
                    title.setEllipsize(TextUtils.TruncateAt.END);
                    return view;
                }
            };
            list.setAdapter(adapter);
            list.setOnItemClickListener((parent,v,index,id) -> inspect(adapter.getItem(index)));
            body.addView(list, new LinearLayout.LayoutParams(-1,0,1));
            dialog = secure(new Dialog(host, android.R.style.Theme_Material_NoActionBar_Fullscreen));
            LinearLayout controls = new LinearLayout(host);
            body.addView(controls);
            footer(controls, "Notification access", () -> { dialog.dismiss(); settings(); });
            footer(controls, "B   Back", dialog::dismiss);
            dialog.setContentView(body);
            dialog.getWindow().setWindowAnimations(0);
            dialog.getWindow().setBackgroundDrawable(new android.graphics.drawable.ColorDrawable(0xff101f33));
            dialog.setOnDismissListener(d -> {
                list.removeCallbacks(refreshTask);
                clearDetail();
                adapter.clear();
                if (current.get() == this) current.clear();
            });
            dialog.setOnShowListener(d -> {
                dialog.getWindow().setLayout(-1,-1);
                View surface=dialog.getWindow().getDecorView();
                surface.setTranslationY(-host.getResources().getDisplayMetrics().heightPixels);
                surface.animate().translationY(0).setDuration(210).start();
            });
        }
        int dp(int n) { return Math.round(n * host.getResources().getDisplayMetrics().density); }
        void footer(LinearLayout row, String label, Runnable action) {
            Button key = new Button(host);
            ConsoleDialog.style(key,true);
            key.setText(label);
            key.setOnClickListener(v -> action.run());
            LinearLayout.LayoutParams slot = new LinearLayout.LayoutParams(0,-2,1);
            slot.topMargin = dp(8);
            if (row.getChildCount() > 0) slot.setMarginStart(dp(8));
            row.addView(key,slot);
        }
        <T extends Dialog> T secure(T d) {
            d.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
            d.getWindow().getDecorView().setSystemUiVisibility(
                    View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_FULLSCREEN
                            | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                            | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
            d.setOnKeyListener(new DialogButtons());
            return d;
        }
        void settings() {
            try { host.startActivity(new Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS)); }
            catch (RuntimeException missing) { toast("Open Notification access in Android Settings."); }
        }
        void schedule() {
            if (scheduled || !dialog.isShowing()) return;
            scheduled = true;
            list.postDelayed(refreshTask, 120);
        }
        void clearDetail() {
            if (detail != null) detail.dismiss();
            detail = null;
            selectedKey = null;
        }
        void refresh() {
            scheduled = false;
            if (!dialog.isShowing()) return;
            if (locked(host) || host.isFinishing() || host.isDestroyed()) {
                dialog.dismiss();
                return;
            }
            adapter.setNotifyOnChange(false);
            adapter.clear();
            Inbox service = listener.get();
            String status = "Waiting for Android to connect. Reopen Notifications to retry.";
            boolean selectedStillActive = false;
            try {
                if (!allowed(host)) {
                    status = "To see alerts here, grant Cartigan notification access in Android Settings. "
                            + "This lets Cartigan read notifications and dismiss individual alerts on request. "
                            + "They stay on this device. You can revoke access at any time.";
                } else if (service != null) {
                    StatusBarNotification[] alerts = service.getActiveNotifications();
                    if (alerts != null) {
                        Arrays.sort(alerts, (a,b) -> Long.compare(b.getPostTime(),a.getPostTime()));
                        for (StatusBarNotification item : alerts) {
                            if (!Process.myUserHandle().equals(item.getUser())) continue;
                            if (item.getKey().equals(selectedKey) && item.getPostTime() == selectedTime)
                                selectedStillActive = true;
                            adapter.add(new Row(item));
                        }
                        status = adapter.isEmpty() ? "All caught up" :
                                adapter.getCount() + " active   ·   Select an alert for details";
                    }
                }
            } catch (RuntimeException unavailable) {
                adapter.clear();
                selectedStillActive = false;
                status = "Unable to read alerts. Check notification access.";
            }
            if (!selectedStillActive) clearDetail();
            summary.setText(status);
            adapter.notifyDataSetChanged();
        }
        final class Row {
            final String key, label, caption;
            final long posted;
            Row(StatusBarNotification item) {
                key = item.getKey();
                posted = item.getPostTime();
                String pkg = item.getPackageName();
                String app = pkg;
                try {
                    android.content.pm.PackageManager pm = host.getPackageManager();
                    app = pm.getApplicationLabel(pm.getApplicationInfo(pkg,0)).toString();
                } catch (android.content.pm.PackageManager.NameNotFoundException ignored) { }
                label = app + "   ·   " + DateUtils.getRelativeTimeSpanString(posted);
                Notification n = item.getNotification();
                String title = n.visibility == Notification.VISIBILITY_PUBLIC ?
                        text(n.extras,Notification.EXTRA_TITLE) : "";
                caption = title.isEmpty() ? "Select for details" : title;
            }
        }
        // Re-read on each action to avoid acting on a replacement notification.
        StatusBarNotification live(Row row) {
            Inbox service = listener.get();
            try {
                if (service != null && !locked(host) && allowed(host)) {
                    StatusBarNotification[] result = service.getActiveNotifications(new String[]{row.key});
                    if (result != null) for (StatusBarNotification item : result)
                        if (row.key.equals(item.getKey()) && row.posted == item.getPostTime()
                                && Process.myUserHandle().equals(item.getUser())) return item;
                }
            } catch (RuntimeException unavailable) { /* Access can be revoked mid-action. */ }
            toast("This alert is no longer available.");
            schedule();
            return null;
        }
        void inspect(Row row) {
            StatusBarNotification item = live(row);
            if (item == null) return;
            clearDetail();
            selectedKey = row.key;
            selectedTime = row.posted;
            Notification n = item.getNotification();
            boolean secret = n.visibility == Notification.VISIBILITY_SECRET;
            String title = secret ? "" : text(n.extras,Notification.EXTRA_TITLE);
            String body = secret ? "" : text(n.extras,Notification.EXTRA_BIG_TEXT);
            if (body.isEmpty() && !secret) body = text(n.extras,Notification.EXTRA_TEXT);
            String message = (title + "\n" + body).trim();
            ConsoleDialog.Builder b = new ConsoleDialog.Builder(host)
                    .setTitle(row.label).setMessage(item.getPackageName() + "\n\n" +
                            (message.isEmpty() ? "No preview available." : message))
                    .setNegativeButton("Back",null);
            if (n.contentIntent != null) b.setPositiveButton("Open",(d,i) -> act(row,true));
            if (item.isClearable() && (n.flags & Notification.FLAG_GROUP_SUMMARY) == 0)
                b.setNeutralButton("Dismiss",(d,i) -> act(row,false));
            detail = secure(b.create());
            detail.show();
        }
        void act(Row row, boolean open) {
            StatusBarNotification item = live(row);
            if (item == null) return;
            try {
                if (open) {
                    PendingIntent intent = item.getNotification().contentIntent;
                    if (intent == null) { schedule(); return; }
                    intent.send();
                    dialog.dismiss();
                } else if (item.isClearable() && (item.getNotification().flags & Notification.FLAG_GROUP_SUMMARY) == 0) {
                    Inbox service = listener.get();
                    if (service != null) service.cancelNotification(item.getKey());
                    schedule();
                }
            } catch (PendingIntent.CanceledException | RuntimeException blocked) {
                toast("Android could not complete that action.");
                schedule();
            }
        }
        void toast(String message) { Toast.makeText(host,message,Toast.LENGTH_SHORT).show(); }
    }
}

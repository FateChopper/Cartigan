package dev.thor.cartigan;

import android.Manifest;
import android.app.Activity;
import android.app.AlertDialog;
import android.app.PendingIntent;
import android.app.RecoverableSecurityException;
import android.content.ClipData;
import android.content.ContentResolver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentSender;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.database.ContentObserver;
import android.database.Cursor;
import android.net.Uri;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.provider.MediaStore;
import android.provider.MediaStore.Images.Media;
import android.provider.Settings;
import java.util.List;
import java.util.TimeZone;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * The pictures that this device took of its screen, as Android knows them. Which ones count and which
 * game they belong to is decided in gallery.rs. Nothing here changes one without Android's own
 * question, and nothing leaves the device unless the player shares it.
 */
final class Shots {
    /** The numbers of the questions, for HomeActivity. */
    static final int ACCESS = 71, DROP = 72, DROP_OLD = 73;
    /** What Rust calls it when the player lets Cartigan see nothing, some, or everything. */
    private static final int NOTHING = 1, SOME = 2, ALL = 3;
    private static final long PAUSE = 350;
    private static final int MOST = 5_000;
    private final Activity activity;
    private final ContentResolver resolver;
    private final Runnable news;
    private final Handler main = new Handler(Looper.getMainLooper());
    private final ExecutorService work = Executors.newSingleThreadExecutor();
    private final Runnable read = () -> {
        if (!work.isShutdown()) work.execute(this::read);
    };
    private final ContentObserver watch = new ContentObserver(main) {
        @Override public void onChange(boolean self) {
            // A new picture says so several times until it is finished.
            main.removeCallbacks(read);
            main.postDelayed(read, PAUSE);
        }
    };
    private boolean watches;
    /** Whether the player had refused once, and Android would still ask, before the last question. */
    private boolean again;
    private Uri leaving;
    private AlertDialog question;

    Shots(Activity activity, Runnable news) {
        this.activity = activity;
        this.news = news;
        resolver = activity.getContentResolver();
    }

    /** The page is open, or shows again. What the player allows can have changed meanwhile. */
    void look() {
        if (work.isShutdown()) return;
        if (!watches) {
            resolver.registerContentObserver(Media.EXTERNAL_CONTENT_URI, true, watch);
            watches = true;
        }
        read.run();
    }

    void rest() {
        if (watches) resolver.unregisterContentObserver(watch);
        watches = false;
        main.removeCallbacks(read);
    }

    void close() {
        rest();
        if (question != null) question.dismiss();
        question = null;
        work.shutdownNow();
    }

    private boolean has(String permission) {
        return activity.checkSelfPermission(permission) == PackageManager.PERMISSION_GRANTED;
    }

    /** Never kept, because the player can change it at any time. */
    private int reach() {
        if (Build.VERSION.SDK_INT < 33) return has(Manifest.permission.READ_EXTERNAL_STORAGE) ? ALL : NOTHING;
        if (has(Manifest.permission.READ_MEDIA_IMAGES)) return ALL;
        boolean some = Build.VERSION.SDK_INT >= 34 && has(Manifest.permission.READ_MEDIA_VISUAL_USER_SELECTED);
        return some ? SOME : NOTHING;
    }

    /** Asks for access, or for more of it. */
    void ask() {
        again = asksAgain();
        String[] wanted = Build.VERSION.SDK_INT < 33 ? new String[] {Manifest.permission.READ_EXTERNAL_STORAGE}
                : Build.VERSION.SDK_INT == 33 ? new String[] {Manifest.permission.READ_MEDIA_IMAGES}
                : new String[] {Manifest.permission.READ_MEDIA_IMAGES, Manifest.permission.READ_MEDIA_VISUAL_USER_SELECTED};
        activity.requestPermissions(wanted, ACCESS);
    }

    /** True only between the first refusal and the last one. */
    private boolean asksAgain() {
        return activity.shouldShowRequestPermissionRationale(
                Build.VERSION.SDK_INT < 33 ? Manifest.permission.READ_EXTERNAL_STORAGE : Manifest.permission.READ_MEDIA_IMAGES);
    }

    void answered() {
        // Someone who closes the first question looks the same as someone Android doesn't ask any
        // more, so that takes an answer without access from before. Android always asks for more than some.
        SharedPreferences saved = activity.getSharedPreferences("shots", Context.MODE_PRIVATE);
        boolean none = reach() == NOTHING, silent = none && !again && !asksAgain() && saved.getBoolean("refused", false);
        saved.edit().putBoolean("refused", none).apply();
        if (silent) {
            // The player said no twice, so Android doesn't ask any more. Its own page still has the switch.
            try {
                activity.startActivity(new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
                        Uri.fromParts("package", activity.getPackageName(), null)));
                Native.say("Turn on Photos under Permissions, then come back.", Native.now());
                news.run();
            } catch (RuntimeException missing) {
                Native.say("Allow Photos for Cartigan in Android's settings.", Native.now());
                news.run();
            }
        }
        read.run();
    }

    private void read() {
        int reach = reach();
        JSONArray rows = new JSONArray();
        if (reach != NOTHING) {
            String[] columns = {Media._ID, Media.DISPLAY_NAME, Media.RELATIVE_PATH, Media.DATE_TAKEN, Media.DATE_MODIFIED,
                    Media.WIDTH, Media.HEIGHT};
            // Letters of either case count. gallery.rs leaves out what only sounds like one.
            String like = Media.RELATIVE_PATH + " LIKE '%screenshot%' OR " + Media.DISPLAY_NAME + " LIKE 'screenshot%'";
            TimeZone zone = TimeZone.getDefault();
            try (Cursor all = resolver.query(Media.EXTERNAL_CONTENT_URI, columns, like, null, Media.DATE_MODIFIED + " DESC")) {
                while (all != null && all.moveToNext() && rows.length() < MOST) {
                    if (Thread.interrupted()) return;
                    long taken = all.getLong(3), time = taken > 0 ? taken : all.getLong(4) * 1000;
                    rows.put(new JSONObject()
                            .put("uri", Uri.withAppendedPath(Media.EXTERNAL_CONTENT_URI, all.getString(0)).toString())
                            .put("name", all.isNull(1) ? "" : all.getString(1))
                            .put("path", all.isNull(2) ? "" : all.getString(2))
                            .put("at", Math.floorDiv(time + zone.getOffset(time), 60_000L))
                            .put("width", Math.max(0, all.getInt(5)))
                            .put("height", Math.max(0, all.getInt(6))));
                }
            } catch (JSONException | RuntimeException gone) {
                // The access can end in the middle of it. Whatever was found is still there.
            }
        }
        Native.shots(reach, rows.toString(), Native.now());
        news.run();
    }

    /** Android's own sheet with every app that takes a picture. Only the chosen one may read it. */
    void share(Uri shot) {
        String type = resolver.getType(shot);
        Intent send = new Intent(Intent.ACTION_SEND).setType(type == null ? "image/*" : type)
                .putExtra(Intent.EXTRA_STREAM, shot).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        send.setClipData(ClipData.newRawUri(null, shot));
        try {
            activity.startActivity(Intent.createChooser(send, null).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION));
        } catch (RuntimeException refused) {
            Native.say("This picture can't be shared.", Native.now());
            news.run();
        }
    }

    /** Asks the player before the picture goes. It stays in Android's bin for 30 days where there is one. */
    void drop(Uri shot) {
        leaving = shot;
        if (Build.VERSION.SDK_INT >= 30) {
            try {
                PendingIntent asks = MediaStore.createTrashRequest(resolver, List.of(shot), true);
                activity.startIntentSenderForResult(asks.getIntentSender(), DROP, null, 0, 0, 0);
            } catch (IntentSender.SendIntentException | RuntimeException gone) {
                failed();
            }
            return;
        }
        if (question != null) question.dismiss();
        question = new AlertDialog.Builder(activity).setMessage("Delete this screenshot? It can't come back.")
                .setNegativeButton("Keep", null)
                .setPositiveButton("Delete", (dialog, which) -> remove(shot, true)).show();
    }

    /** Only for Android 10, after the player said yes. Android may ask once more for a picture of another app. */
    private void remove(Uri shot, boolean asks) {
        if (work.isShutdown()) return;
        work.execute(() -> {
            try {
                resolver.delete(shot, null, null);
                read();
            } catch (RecoverableSecurityException wanted) {
                if (!asks) {
                    failed();
                    return;
                }
                main.post(() -> {
                    try {
                        activity.startIntentSenderForResult(wanted.getUserAction().getActionIntent().getIntentSender(), DROP_OLD, null, 0, 0, 0);
                    } catch (IntentSender.SendIntentException | RuntimeException refused) {
                        failed();
                    }
                });
            } catch (RuntimeException refused) {
                failed();
            }
        });
    }

    void dropped(int request, boolean yes) {
        Uri shot = leaving;
        leaving = null;
        if (yes && request == DROP_OLD && shot != null) remove(shot, false);
        else read.run();
    }

    private void failed() {
        Native.say("This picture can't be deleted here.", Native.now());
        news.run();
    }
}

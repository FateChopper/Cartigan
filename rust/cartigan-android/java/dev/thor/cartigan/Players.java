package dev.thor.cartigan;

import android.app.PendingIntent;
import android.content.Context;
import android.content.Intent;
import android.graphics.Bitmap;
import android.media.MediaMetadata;
import android.media.session.MediaController;
import android.media.session.MediaSession;
import android.media.session.MediaSessionManager;
import android.media.session.PlaybackState;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import java.io.IOException;
import java.util.ArrayList;
import java.util.List;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * What another app plays, and its buttons. Android shows it to whoever may read the notifications.
 * Like those it goes to the screen and nowhere else: nothing here saves, logs or sends it.
 */
final class Players {
    /** Pixels of a cover. */
    private static final int COVER = 512;
    private static final Handler main = new Handler(Looper.getMainLooper());

    /** `since` is a time of SystemClock.elapsedRealtime(), and the others are milliseconds. */
    record Now(String app, String title, String maker, int cover, boolean plays, boolean back, boolean next,
               long place, long since, float speed, long length) {
        /** Whether the screen shows the same for both. */
        boolean same(Now other) {
            return app.equals(other.app) && title.equals(other.title) && maker.equals(other.maker) && cover == other.cover
                    && plays == other.plays && back == other.back && next == other.next && speed == other.speed
                    && length == other.length && Math.abs(at() - other.at()) < DRIFT;
        }

        /** Where the track is now. */
        long at() {
            long at = plays ? place + (long) ((SystemClock.elapsedRealtime() - since) * speed) : place;
            return Math.max(0, length > 0 ? Math.min(length, at) : at);
        }
    }

    /** All of this belongs to the main thread. */
    private static Notices host;
    private static MediaSessionManager manager;
    private static final List<MediaController> all = new ArrayList<>();
    private static MediaController chosen;
    private static Now now;
    /** What the screens know. */
    private static Now told;
    /** The covers have numbers, because the threads that read pictures ask later. */
    private static volatile Bitmap cover;
    private static volatile int number;
    private static int covers;

    /** What the chosen one plays. Reading it copies the cover, so that only happens when it changed. */
    private static MediaMetadata data;
    private static boolean stale;

    /** An app may have no track for a moment between two of them. */
    private static final int GRACE = 1200;
    /** Where a track is only counts as news if it is this many milliseconds from where it should be. */
    private static final int DRIFT = 1500;

    private static final Runnable changed = Players::read, lost = Players::end;
    /** After a press the strip already shows what should happen, so it hears of it in any case. */
    private static final Runnable again = () -> {
        read();
        tell();
    };
    private static final MediaSessionManager.OnActiveSessionsChangedListener sessions = Players::follow;
    private static final MediaController.Callback heard = new MediaController.Callback() {
        @Override public void onPlaybackStateChanged(PlaybackState state) { soon(); }
        @Override public void onMetadataChanged(MediaMetadata data) {
            stale = true;
            soon();
        }
        @Override public void onSessionDestroyed() { soon(); }
    };

    private Players() {}

    static void start(Notices notices) {
        stop(host);
        host = notices;
        manager = notices.getSystemService(MediaSessionManager.class);
        try {
            manager.addOnActiveSessionsChangedListener(sessions, Notices.name(notices), main);
            follow(manager.getActiveSessions(Notices.name(notices)));
        } catch (SecurityException notYet) {
            // The player took it back a moment ago.
            stop(notices);
        }
    }

    /** Does nothing if a newer one took over. */
    static void stop(Notices notices) {
        if (host == null || host != notices) return;
        if (manager != null) manager.removeOnActiveSessionsChangedListener(sessions);
        manager = null;
        host = null;
        main.removeCallbacks(changed);
        main.removeCallbacks(again);
        follow(null);
        end();
    }

    /** What the screen shows, or null. */
    static Now now() { return now; }

    /** Whether Android shows Cartigan what others play, and none of them plays anything. */
    static boolean quiet() {
        if (host == null) return false;
        try {
            for (MediaController each : all) if (plays(each.getPlaybackState())) return false;
        } catch (RuntimeException unknown) {
            return false;
        }
        return true;
    }

    /** Whether something plays on another device, such as a TV, whose volume the buttons change then. */
    static boolean isElsewhere() {
        try {
            for (MediaController each : all) {
                MediaController.PlaybackInfo info = each.getPlaybackInfo();
                if (info != null && info.getPlaybackType() == MediaController.PlaybackInfo.PLAYBACK_TYPE_REMOTE && plays(each.getPlaybackState())) return true;
            }
        } catch (RuntimeException unknown) {
            // Then it counts as playing here.
        }
        return false;
    }

    /** The picture of what plays, or null. */
    static Bitmap picture() { return cover; }

    /** A copy of a cover for one use, from any thread. */
    static Bitmap picture(int which, int side) throws IOException {
        Bitmap own = cover;
        if (own == null || which != number) throw new IOException("Another one plays");
        double scale = Math.min(1, side / (double) Math.max(own.getWidth(), own.getHeight()));
        Bitmap copy = Bitmap.createScaledBitmap(own, Math.max(1, (int) (own.getWidth() * scale)), Math.max(1, (int) (own.getHeight() * scale)), true);
        return copy == own ? own.copy(Bitmap.Config.ARGB_8888, false) : copy;
    }

    private static void follow(List<MediaController> found) {
        for (MediaController each : all) each.unregisterCallback(heard);
        all.clear();
        // What the callbacks had to say on their way is lost.
        stale = true;
        if (found != null && host != null) {
            for (MediaController each : found) {
                if (each.getPackageName().equals(host.getPackageName())) continue;
                each.registerCallback(heard, main);
                all.add(each);
            }
        }
        read();
    }

    /** Some apps tell many times a second where they are. */
    private static void soon() {
        if (host != null && !main.hasCallbacks(changed)) main.postDelayed(changed, 120);
    }

    private static boolean plays(PlaybackState state) {
        return state != null && switch (state.getState()) {
            case PlaybackState.STATE_PLAYING, PlaybackState.STATE_BUFFERING, PlaybackState.STATE_CONNECTING,
                    PlaybackState.STATE_FAST_FORWARDING, PlaybackState.STATE_REWINDING, PlaybackState.STATE_SKIPPING_TO_NEXT,
                    PlaybackState.STATE_SKIPPING_TO_PREVIOUS, PlaybackState.STATE_SKIPPING_TO_QUEUE_ITEM -> true;
            default -> false;
        };
    }

    /** Whoever plays comes first, and one that pauses stays until another one plays. */
    private static MediaController choose() {
        MediaSession.Token before = chosen == null ? null : chosen.getSessionToken();
        MediaController waits = null;
        for (MediaController each : all) {
            PlaybackState state = each.getPlaybackState();
            boolean own = each.getSessionToken().equals(before);
            if (plays(state)) {
                // The first in Android's list is the one that its media buttons reach.
                if (own || waits == null || !plays(waits.getPlaybackState())) waits = each;
            } else if (state != null && state.getState() == PlaybackState.STATE_PAUSED && (waits == null || own && !plays(waits.getPlaybackState()))) {
                waits = each;
            }
        }
        return waits;
    }

    private static void read() {
        main.removeCallbacks(changed);
        MediaController next = null;
        Now found = null;
        try {
            next = choose();
            if (next != null) {
                if (chosen == null || !next.getSessionToken().equals(chosen.getSessionToken())) stale = true;
                found = describe(next);
            }
        } catch (RuntimeException gone) {
            // Its app ended a moment ago.
        }
        if (found == null) {
            if (now != null && !main.hasCallbacks(lost)) main.postDelayed(lost, GRACE);
            return;
        }
        main.removeCallbacks(lost);
        chosen = next;
        now = found;
        // Some apps tell every second where they are, which the screen knows by itself.
        if (told == null || !told.same(found)) tell();
    }

    /** Nothing plays any more. */
    private static void end() {
        main.removeCallbacks(lost);
        boolean known = now == null;
        chosen = null;
        now = null;
        data = null;
        keep(null);
        if (!known) tell();
    }

    private static Now describe(MediaController from) {
        PlaybackState state = from.getPlaybackState();
        if (stale) {
            data = from.getMetadata();
            keep(data == null ? null : art(data));
            stale = false;
        }
        String title = "", maker = "";
        long length = 0;
        if (data != null) {
            title = first(data, MediaMetadata.METADATA_KEY_DISPLAY_TITLE, MediaMetadata.METADATA_KEY_TITLE);
            maker = first(data, MediaMetadata.METADATA_KEY_ARTIST, MediaMetadata.METADATA_KEY_ALBUM_ARTIST, MediaMetadata.METADATA_KEY_DISPLAY_SUBTITLE);
            length = Math.max(0, data.getLong(MediaMetadata.METADATA_KEY_DURATION));
        }
        long can = state.getActions();
        return new Now(host.label(from.getPackageName()), title, maker, number, plays(state),
                (can & PlaybackState.ACTION_SKIP_TO_PREVIOUS) != 0, (can & PlaybackState.ACTION_SKIP_TO_NEXT) != 0,
                Math.max(0, state.getPosition()), state.getLastPositionUpdateTime() > 0 ? state.getLastPositionUpdateTime() : SystemClock.elapsedRealtime(),
                state.getState() == PlaybackState.STATE_PLAYING ? state.getPlaybackSpeed() : 0, length);
    }

    private static String first(MediaMetadata data, String... keys) {
        for (String key : keys) {
            CharSequence text = data.getText(key);
            String line = text == null ? "" : Notices.line(text);
            if (!line.isEmpty()) return line;
        }
        return "";
    }

    private static Bitmap art(MediaMetadata data) {
        for (String key : new String[] {MediaMetadata.METADATA_KEY_ALBUM_ART, MediaMetadata.METADATA_KEY_ART, MediaMetadata.METADATA_KEY_DISPLAY_ICON}) {
            Bitmap picture = data.getBitmap(key);
            if (picture != null) return picture;
        }
        return null;
    }

    /** Android hands over a new copy every time, so only another picture gets another number. */
    private static void keep(Bitmap picture) {
        if (picture == null) {
            cover = null;
            number = 0;
            return;
        }
        Bitmap plain = picture.getConfig() == Bitmap.Config.HARDWARE ? picture.copy(Bitmap.Config.ARGB_8888, false) : picture;
        double scale = Math.min(1, COVER / (double) Math.max(plain.getWidth(), plain.getHeight()));
        Bitmap small = Bitmap.createScaledBitmap(plain, Math.max(1, (int) (plain.getWidth() * scale)), Math.max(1, (int) (plain.getHeight() * scale)), true);
        Bitmap before = cover;
        if (before != null && before.sameAs(small)) return;
        cover = small;
        number = ++covers;
    }

    /** Tells the window and the quick menu. */
    static void tell() {
        String row = "";
        Now guest = now;
        told = guest;
        if (guest != null) {
            try {
                row = new JSONObject().put("app", guest.app).put("title", guest.title).put("maker", guest.maker).put("cover", guest.cover)
                        .put("plays", guest.plays).put("back", guest.back).put("next", guest.next).put("place", guest.at() / 1000.0)
                        .put("length", guest.length / 1000.0).put("speed", (double) guest.speed).toString();
            } catch (JSONException odd) {
                // A speed that is no number. Then it isn't shown.
            }
        }
        Native.guest(row, Native.now());
        Notices.settle();
        QuickMenu.played();
    }

    /** One of its buttons. `what` is a word of guest.rs. */
    static void use(Context context, String what, int display) {
        MediaController from = chosen;
        if (from == null) return;
        MediaController.TransportControls keys = from.getTransportControls();
        try {
            switch (what) {
                case "back" -> keys.skipToPrevious();
                case "next" -> keys.skipToNext();
                case "toggle" -> {
                    if (plays(from.getPlaybackState())) keys.pause();
                    else keys.play();
                }
                default -> {
                    PendingIntent page = from.getSessionActivity();
                    Intent app = context.getPackageManager().getLaunchIntentForPackage(from.getPackageName());
                    if (page != null) Notices.open(context, page, display);
                    else if (app != null) {
                        context.startActivity(app.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK), android.app.ActivityOptions.makeBasic().setLaunchDisplayId(display).toBundle());
                    }
                }
            }
        } catch (android.content.IntentSender.SendIntentException | RuntimeException gone) {
            // The app ended a moment ago.
        }
        // What it really does now, even if the app says nothing.
        main.removeCallbacks(again);
        main.postDelayed(again, 700);
    }
}

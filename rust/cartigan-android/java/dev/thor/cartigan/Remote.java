package dev.thor.cartigan;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.media.AudioManager;
import android.media.MediaMetadata;
import android.media.session.MediaSession;
import android.media.session.PlaybackState;
import android.os.SystemClock;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * Lets the buttons on headphones, Bluetooth speakers and keyboards play, pause and skip Cartigan's
 * music, and tells them which song it is. A game or another app gets those buttons as soon as it
 * has the speakers.
 */
final class Remote extends BroadcastReceiver {
    private static final int PLAY = 0, PAUSE = 1, NEXT = 2, PREVIOUS = 3;
    private static final long KEYS = PlaybackState.ACTION_PLAY | PlaybackState.ACTION_PAUSE | PlaybackState.ACTION_PLAY_PAUSE
            | PlaybackState.ACTION_SKIP_TO_NEXT | PlaybackState.ACTION_SKIP_TO_PREVIOUS;
    private final Context context;
    private final MediaSession session;
    private final Runnable settled;
    /** Music plays, and it is a song of the player and not Cartigan's own. */
    private boolean plays, own, before;
    /** What the others know: the song, where it was, and when that was. */
    private String told = "";
    private long from, since;

    Remote(Context context, Runnable settled) {
        this.context = context;
        this.settled = settled;
        session = new MediaSession(context, "Cartigan");
        session.setCallback(new MediaSession.Callback() {
            @Override public void onPlay() { press(PLAY); }
            @Override public void onPause() { press(PAUSE); }
            @Override public void onStop() { press(PAUSE); }
            @Override public void onSkipToNext() { press(NEXT); }
            @Override public void onSkipToPrevious() { press(PREVIOUS); }
        });
        context.registerReceiver(this, new IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY));
    }

    /** The headphones came off. The player's songs don't go on aloud, but the console's own music may. */
    @Override public void onReceive(Context context, Intent intent) {
        if (!plays || !own) return;
        // Not like a press on pause, which would also keep the next start of Cartigan silent.
        Native.musicLost(Native.now());
        settled.run();
    }

    private void press(int key) {
        Native.musicKey(key, Native.now());
        settled.run();
    }

    /** Tells what is new. `sounds` says whether Cartigan has the speakers, which can take a moment. */
    void tell(boolean sounds) {
        String row = Native.heard(Native.now());
        try {
            if (row == null) {
                plays = false;
                session.setActive(false);
                told = "";
                return;
            }
            JSONObject song = new JSONObject(row);
            plays = sounds && song.getBoolean("plays");
            own = song.getBoolean("own");
            // It only takes the buttons once there was music.
            before |= plays;
            if (!before) return;
            long whole = (long) (1000 * song.getDouble("length")), place = (long) (1000 * song.getDouble("place")), now = SystemClock.elapsedRealtime();
            String name = song.getString("title") + "\n" + song.getString("maker") + "\n" + whole + plays;
            long expected = plays ? from + now - since : from;
            // This runs after every press, and most of them have nothing to do with music.
            if (name.equals(told) && Math.abs(place - expected) < 1500) return;
            told = name;
            from = place;
            since = now;
            MediaMetadata.Builder data = new MediaMetadata.Builder()
                    .putString(MediaMetadata.METADATA_KEY_TITLE, song.getString("title"))
                    .putString(MediaMetadata.METADATA_KEY_ARTIST, song.getString("maker"));
            if (whole > 0) data.putLong(MediaMetadata.METADATA_KEY_DURATION, whole);
            session.setMetadata(data.build());
            session.setPlaybackState(new PlaybackState.Builder().setActions(KEYS)
                    .setState(plays ? PlaybackState.STATE_PLAYING : PlaybackState.STATE_PAUSED, place, plays ? 1 : 0).build());
            session.setActive(true);
        } catch (JSONException impossible) {
            // Every value is there.
        }
    }

    void close() {
        context.unregisterReceiver(this);
        session.release();
    }
}

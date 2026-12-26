package dev.thor.cartigan;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.media.AudioManager;
import android.media.MediaMetadata;
import android.media.session.MediaSession;
import android.media.session.PlaybackState;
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
    private boolean plays, own;
    private String title = "";
    private long length = -1;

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
        if (plays && own) press(PAUSE);
    }

    private void press(int key) {
        Native.musicKey(key, Native.now());
        settled.run();
    }

    /** Something about the music changed. */
    void tell(boolean plays, boolean own) {
        this.plays = plays;
        this.own = own;
        String row = Native.heard(Native.now());
        if (row == null) {
            session.setActive(false);
            return;
        }
        try {
            JSONObject song = new JSONObject(row);
            String name = song.getString("title") + "\n" + song.getString("maker");
            long whole = (long) (1000 * song.getDouble("length"));
            if (!name.equals(title) || whole != length) {
                title = name;
                length = whole;
                MediaMetadata.Builder data = new MediaMetadata.Builder()
                        .putString(MediaMetadata.METADATA_KEY_TITLE, song.getString("title"))
                        .putString(MediaMetadata.METADATA_KEY_ARTIST, song.getString("maker"));
                if (whole > 0) data.putLong(MediaMetadata.METADATA_KEY_DURATION, whole);
                session.setMetadata(data.build());
            }
            session.setPlaybackState(new PlaybackState.Builder().setActions(KEYS)
                    .setState(plays ? PlaybackState.STATE_PLAYING : PlaybackState.STATE_PAUSED, (long) (1000 * song.getDouble("place")), plays ? 1 : 0).build());
            // It only takes the buttons once there was music.
            if (plays) session.setActive(true);
        } catch (JSONException impossible) {
            // Every value is there.
        }
    }

    void close() {
        context.unregisterReceiver(this);
        session.release();
    }
}

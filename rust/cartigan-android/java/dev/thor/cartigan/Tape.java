package dev.thor.cartigan;

import android.content.Context;
import android.media.AudioAttributes;
import android.media.MediaPlayer;
import android.net.Uri;
import android.os.Handler;
import android.os.HandlerThread;
import java.io.IOException;
import java.util.ArrayList;
import java.util.List;

/**
 * Plays the player's own music files. Everything happens on a thread of its own, because a file on a
 * slow card can take a while to open. It tells Rust where it is, when a song ends, and what it can't play.
 */
final class Tape {
    /** Milliseconds between two steps of a fade, and what a whole fade takes. */
    private static final int STEP = 15, FADE = 120;
    private final Context context;
    private final AudioAttributes kind;
    private final Runnable news;
    private final HandlerThread thread = new HandlerThread("tape");
    private final Handler on;
    private final Runnable fading = this::fade;
    /** The deck that plays, and the ones that still fade out. */
    private Deck deck;
    private final List<Deck> leaving = new ArrayList<>();
    private float volume, duck = 1;
    /** Another app needs quiet for a moment, and the song goes on after that. */
    private boolean waits;
    /** Something is heard, or will be in a moment. */
    private volatile boolean sounds;

    /** One open file. */
    private static final class Deck {
        final String uri;
        final MediaPlayer player = new MediaPlayer();
        float level;
        boolean ready;
        Deck(String uri) { this.uri = uri; }
    }

    Tape(Context context, AudioAttributes kind, Runnable news) {
        this.context = context.getApplicationContext();
        this.kind = kind;
        this.news = news;
        thread.start();
        on = new Handler(thread.getLooper());
    }

    boolean sounds() { return sounds; }

    /** Goes on with a file that plays already, unless `seek` asks for another place in it. */
    void play(String uri, double at, float volume, boolean seek) {
        sounds = true;
        on.post(() -> {
            sounds = true;
            this.volume = volume;
            if (deck != null && deck.uri.equals(uri)) {
                if (seek && deck.ready) go(deck, at);
                else if (seek) open(uri, at);
            } else {
                open(uri, at);
            }
            fade();
        });
    }

    void stop() {
        on.post(() -> {
            leave();
            fade();
        });
    }

    /** Another app needs quiet, or doesn't any more. */
    void duck(float level) {
        on.post(() -> {
            duck = level;
            wait(level == 0);
            fade();
        });
    }

    private void wait(boolean on) {
        if (waits == on) return;
        waits = on;
        if (deck == null || !deck.ready) return;
        try {
            if (!on) {
                start(deck);
            } else if (deck.player.isPlaying()) {
                deck.player.pause();
                Native.songWaits(deck.uri, deck.player.getCurrentPosition() / 1000.0);
                news.run();
            }
        } catch (IllegalStateException broken) {
            fail(deck);
        }
    }

    void close() {
        stop();
        on.postDelayed(thread::quitSafely, 2 * FADE);
    }

    private void leave() {
        if (deck == null) return;
        if (deck.ready) leaving.add(deck);
        else deck.player.release();
        deck = null;
    }

    private void open(String uri, double at) {
        leave();
        Deck next = new Deck(uri);
        deck = next;
        MediaPlayer player = next.player;
        player.setOnPreparedListener(same -> {
            if (deck != next) return;
            next.ready = true;
            // It comes up softly where it was, and starts at once at its beginning.
            next.level = at > 0.05 ? 0 : 1;
            player.setVolume(next.level * volume * duck, next.level * volume * duck);
            go(next, at);
            fade();
        });
        player.setOnSeekCompleteListener(same -> {
            if (deck == next) start(next);
        });
        player.setOnCompletionListener(same -> {
            if (deck != next) return;
            Native.songEnded(uri, Native.now());
            news.run();
        });
        player.setOnErrorListener((same, what, extra) -> {
            if (deck == next) fail(next);
            return true;
        });
        try {
            player.setAudioAttributes(kind);
            player.setDataSource(context, Uri.parse(uri));
            player.prepareAsync();
        } catch (IOException | RuntimeException unreadable) {
            fail(next);
        }
    }

    private void go(Deck here, double at) {
        try {
            int place = (int) Math.round(at * 1000);
            if (place > 50 || here.player.getCurrentPosition() > 50) here.player.seekTo(place, MediaPlayer.SEEK_CLOSEST);
            else start(here);
        } catch (IllegalStateException broken) {
            fail(here);
        }
    }

    private void start(Deck here) {
        try {
            if (waits) {
                Native.songWaits(here.uri, here.player.getCurrentPosition() / 1000.0);
                news.run();
                return;
            }
            here.player.start();
            Native.songAt(here.uri, here.player.getCurrentPosition() / 1000.0, here.player.getDuration() / 1000.0, Native.now());
            news.run();
        } catch (IllegalStateException broken) {
            fail(here);
        }
    }

    private void fail(Deck here) {
        here.player.release();
        if (deck == here) deck = null;
        Native.songFailed(here.uri, Native.now());
        news.run();
    }

    /** One step of every fade, and the next one soon if there is more to do. */
    private void fade() {
        on.removeCallbacks(fading);
        boolean more = false;
        for (int i = leaving.size() - 1; i >= 0; i--) {
            Deck old = leaving.get(i);
            old.level = Math.max(0, old.level - (float) STEP / FADE);
            if (old.level > 0) {
                old.player.setVolume(old.level * volume * duck, old.level * volume * duck);
                more = true;
            } else {
                old.player.release();
                leaving.remove(i);
            }
        }
        if (deck != null && deck.ready) {
            deck.level = Math.min(1, deck.level + (float) STEP / FADE);
            deck.player.setVolume(deck.level * volume * duck, deck.level * volume * duck);
            more |= deck.level < 1;
        }
        if (more) on.postDelayed(fading, STEP);
        else sounds = deck != null;
    }
}

package dev.thor.cartigan;

import android.content.Context;
import android.media.AudioAttributes;
import android.media.AudioFocusRequest;
import android.media.AudioFormat;
import android.media.AudioManager;
import android.media.AudioPlaybackConfiguration;
import android.media.AudioTrack;
import android.os.Handler;
import android.os.Looper;
import java.util.List;

/**
 * Plays what Rust composes, and the player's own files with Tape.java. There is a thread and an open
 * track only while something composed sounds. Every method belongs to the main thread.
 */
final class Music implements AudioManager.OnAudioFocusChangeListener {
    private static final int RATE = 48_000, BLOCK = 2 * 1024;
    private static final AudioAttributes KIND = new AudioAttributes.Builder()
            .setUsage(AudioAttributes.USAGE_MEDIA).setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build();
    private final AudioManager manager;
    private final AudioFocusRequest focus;
    /** Other apps can ask for quiet at any time. */
    private volatile float duck = 1;
    private volatile boolean composed, closed;
    private final Tape tape;
    /** The file to play, or null for what Rust composes. */
    private String uri;
    private double at, since;
    private float volume;
    private final Runnable lost, held, free, news;
    private final Handler main = new Handler(Looper.getMainLooper());
    private final Runnable again = () -> start(true, true, false);
    private int tries;
    /** Android tells when anything starts or stops to sound, so nobody has to keep looking. */
    private final AudioManager.AudioPlaybackCallback others = new AudioManager.AudioPlaybackCallback() {
        @Override public void onPlaybackConfigChanged(List<AudioPlaybackConfiguration> all) {
            if (!gaveUp || play(all)) return;
            watch(false);
            free.run();
        }
    };
    private boolean watches, gaveUp;
    private boolean focused;
    private Thread thread;

    /**
     * `lost` runs when the speakers belong to another app from now on, `held` when something still
     * sounds after a few tries, and `free` when that ended.
     */
    Music(Context context, Runnable lost, Runnable held, Runnable free, Runnable news) {
        this.lost = lost;
        this.held = held;
        this.free = free;
        this.news = news;
        tape = new Tape(context, KIND, news);
        manager = context.getSystemService(AudioManager.class);
        focus = new AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
                .setAudioAttributes(KIND).setOnAudioFocusChangeListener(this).build();
    }

    /** `polite` leaves the speakers to an app that already uses them. */
    void play(boolean on, boolean polite) {
        uri = null;
        start(on, polite, false);
    }

    /** The same with a file, from `at` seconds on. Without `seek`, a file that plays already goes on. */
    void play(String uri, double at, float volume, boolean seek, boolean polite) {
        this.uri = uri;
        this.at = at;
        this.volume = volume;
        since = Native.now();
        start(true, polite, seek);
    }

    private void start(boolean on, boolean polite, boolean seek) {
        main.removeCallbacks(again);
        // Nothing may be left that listens after that.
        if (closed) return;
        composed = on && uri == null;
        if (uri == null) tape.stop();
        if (!on || !polite) tries = 0;
        if (!on) {
            // Gone while it fades, so a game never waits for the speakers.
            if (focused) manager.abandonAudioFocusRequest(focus);
            focused = false;
            // After giving up it still waits for the end of what sounds.
            if (!gaveUp) watch(false);
            return;
        }
        gaveUp = false;
        if (!focused) {
            // Our own music may still be fading out.
            if (polite && thread == null && !tape.sounds() && othersPlay()) {
                // A game that just went to the back needs a moment to fall silent.
                watch(true);
                if (tries++ < 3) {
                    main.postDelayed(again, 1000);
                } else {
                    gaveUp = true;
                    // The next time it is as patient again.
                    tries = 0;
                    held.run();
                }
                return;
            }
            watch(false);
            focused = manager.requestAudioFocus(focus) == AudioManager.AUDIOFOCUS_REQUEST_GRANTED;
            duck = focused ? 1 : 0;
            tape.duck(duck);
            tries = 0;
            if (!focused) {
                lost.run();
                return;
            }
            main.post(news);
        }
        if (uri != null) {
            // Getting the speakers may have taken a moment.
            if (!closed) tape.play(uri, at + Native.now() - since, volume, seek);
            return;
        }
        synchronized (this) {
            if (thread == null && !closed) {
                thread = new Thread(this::run, "music");
                thread.start();
            }
        }
    }

    /** Another app plays music or a video. Our own short sounds count as a game's. */
    private boolean othersPlay() { return play(manager.getActivePlaybackConfigurations()); }

    private static boolean play(List<AudioPlaybackConfiguration> all) {
        for (AudioPlaybackConfiguration player : all) {
            if (player.getAudioAttributes().getUsage() == AudioAttributes.USAGE_MEDIA) return true;
        }
        return false;
    }

    private void watch(boolean on) {
        if (!on) gaveUp = false;
        if (watches == on) return;
        watches = on;
        if (on) manager.registerAudioPlaybackCallback(others, main);
        else manager.unregisterAudioPlaybackCallback(others);
    }

    /** Whether the speakers are ours. */
    boolean sounds() { return focused; }

    void close() {
        play(false, true);
        watch(false);
        closed = true;
        tape.close();
    }

    @Override public void onAudioFocusChange(int change) {
        duck = change == AudioManager.AUDIOFOCUS_GAIN ? 1
                : change == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK ? 0.25f : 0;
        tape.duck(duck);
        if (change != AudioManager.AUDIOFOCUS_LOSS) return;
        focused = false;
        lost.run();
    }

    private void run() {
        AudioTrack track = null;
        try {
            AudioFormat format = new AudioFormat.Builder().setSampleRate(RATE)
                    .setEncoding(AudioFormat.ENCODING_PCM_FLOAT).setChannelMask(AudioFormat.CHANNEL_OUT_STEREO).build();
            int least = AudioTrack.getMinBufferSize(RATE, AudioFormat.CHANNEL_OUT_STEREO, AudioFormat.ENCODING_PCM_FLOAT);
            track = new AudioTrack.Builder().setAudioAttributes(KIND).setAudioFormat(format)
                    .setBufferSizeInBytes(Math.max(2 * least, 16 * BLOCK)).build();
            track.play();
            float[] block = new float[BLOCK];
            float level = 1;
            while (!closed) {
                boolean sounds = Native.music(block);
                if (!sounds) {
                    // Checked together with starting, so no request gets lost in between.
                    synchronized (this) {
                        if (!composed) {
                            thread = null;
                            return;
                        }
                    }
                    java.util.Arrays.fill(block, 0);
                }
                if (level != duck) track.setVolume(level = duck);
                if (track.write(block, 0, block.length, AudioTrack.WRITE_BLOCKING) < 0) break;
            }
        } catch (RuntimeException broken) {
            // Without a working speaker there is no music, and nothing else changes.
        } finally {
            if (track != null) track.release();
            synchronized (this) {
                if (thread == Thread.currentThread()) thread = null;
            }
        }
    }
}

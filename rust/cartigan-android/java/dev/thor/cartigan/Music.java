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

/**
 * Plays what Rust composes. There is a thread and an open track only while something sounds. Every
 * method belongs to the main thread.
 */
final class Music implements AudioManager.OnAudioFocusChangeListener {
    private static final int RATE = 48_000, BLOCK = 2 * 1024;
    private static final AudioAttributes KIND = new AudioAttributes.Builder()
            .setUsage(AudioAttributes.USAGE_MEDIA).setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build();
    private final AudioManager manager;
    private final AudioFocusRequest focus;
    /** Other apps can ask for quiet at any time. */
    private volatile float duck = 1;
    private volatile boolean wanted, closed;
    private final Runnable lost;
    private final Handler main = new Handler(Looper.getMainLooper());
    private final Runnable again = () -> play(true, true);
    private int tries;
    private boolean focused;
    private Thread thread;

    /** `lost` runs when the speakers belong to another app from now on. */
    Music(Context context, Runnable lost) {
        this.lost = lost;
        manager = context.getSystemService(AudioManager.class);
        focus = new AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
                .setAudioAttributes(KIND).setOnAudioFocusChangeListener(this).build();
    }

    /** `polite` leaves the speakers to an app that already uses them. */
    void play(boolean on, boolean polite) {
        main.removeCallbacks(again);
        wanted = on;
        if (!on || !polite) tries = 0;
        if (!on) {
            // Gone while it fades, so a game never waits for the speakers.
            if (focused) manager.abandonAudioFocusRequest(focus);
            focused = false;
            return;
        }
        if (!focused) {
            // Our own music may still be fading out.
            if (polite && thread == null && othersPlay()) {
                // A game that just went to the back needs a moment to fall silent.
                if (tries++ < 3) main.postDelayed(again, 1000);
                else lost.run();
                return;
            }
            focused = manager.requestAudioFocus(focus) == AudioManager.AUDIOFOCUS_REQUEST_GRANTED;
            duck = focused ? 1 : 0;
            tries = 0;
            if (!focused) {
                lost.run();
                return;
            }
        }
        synchronized (this) {
            if (thread == null && !closed) {
                thread = new Thread(this::run, "music");
                thread.start();
            }
        }
    }

    /** Another app plays music or a video. Our own short sounds count as a game's. */
    private boolean othersPlay() {
        for (AudioPlaybackConfiguration player : manager.getActivePlaybackConfigurations()) {
            if (player.getAudioAttributes().getUsage() == AudioAttributes.USAGE_MEDIA) return true;
        }
        return false;
    }

    void close() {
        play(false, true);
        closed = true;
    }

    @Override public void onAudioFocusChange(int change) {
        duck = change == AudioManager.AUDIOFOCUS_GAIN ? 1
                : change == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK ? 0.25f : 0;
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
                        if (!wanted) {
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

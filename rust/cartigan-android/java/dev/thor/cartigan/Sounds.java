package dev.thor.cartigan;

import android.media.AudioAttributes;
import android.media.AudioFormat;
import android.media.AudioTrack;
import android.os.Handler;
import android.os.HandlerThread;
import java.util.Iterator;
import java.util.LinkedHashMap;

/**
 * Plays the short sounds that Rust makes. Each is made once and then kept. Rust has a few versions of
 * every sound and takes turns, so a quick second one lets the first one ring out.
 */
final class Sounds {
    /** Android gives an app about 40 tracks, and the music needs one. */
    private static final int KEPT = 32, MADE = 64;
    /** The one that waited longest comes first. */
    private final LinkedHashMap<Integer, AudioTrack> tracks = new LinkedHashMap<>(32, 0.75f, true);
    /** Making a sound takes longer than handing it over, so more of them stay as they are. */
    private final LinkedHashMap<Integer, float[]> made = new LinkedHashMap<>(64, 0.75f, true) {
        @Override protected boolean removeEldestEntry(java.util.Map.Entry<Integer, float[]> oldest) { return size() > MADE; }
    };
    private final Handler thread;

    Sounds() {
        HandlerThread worker = new HandlerThread("sounds", android.os.Process.THREAD_PRIORITY_AUDIO);
        worker.start();
        thread = new Handler(worker.getLooper());
    }

    /** Makes a sound that will be heard soon. */
    void prepare(int number) {
        thread.post(() -> {
            try {
                track(number);
            } catch (RuntimeException noAudioYet) {
                // Right after a start Android may not have audio. Playing tries again.
            }
        });
    }

    void play(int number, float loudness) {
        // Before the sounds that are only prepared, so a button never waits for them.
        thread.postAtFrontOfQueue(() -> {
            try {
                AudioTrack track = track(number);
                if (track == null) return;
                track.stop();
                track.setPlaybackHeadPosition(0);
                track.setVolume(loudness);
                track.play();
            } catch (RuntimeException audioRestarted) {
                AudioTrack broken = tracks.remove(number);
                if (broken != null) broken.release();
            }
        });
    }

    void close() {
        thread.post(() -> {
            for (AudioTrack track : tracks.values()) track.release();
            thread.getLooper().quit();
        });
    }

    private AudioTrack track(int number) {
        AudioTrack known = tracks.get(number);
        if (known != null) return known;
        float[] samples = made.get(number);
        if (samples == null) samples = Native.sound(number);
        if (samples == null || samples.length == 0) return null;
        made.put(number, samples);
        AudioTrack track = new AudioTrack.Builder()
                .setAudioAttributes(new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME)
                        .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION).build())
                .setAudioFormat(new AudioFormat.Builder().setSampleRate(48000)
                        .setEncoding(AudioFormat.ENCODING_PCM_FLOAT)
                        .setChannelMask(AudioFormat.CHANNEL_OUT_STEREO).build())
                .setTransferMode(AudioTrack.MODE_STATIC)
                .setBufferSizeInBytes(samples.length * 4)
                .build();
        track.write(samples, 0, samples.length, AudioTrack.WRITE_BLOCKING);
        tracks.put(number, track);
        Iterator<AudioTrack> oldest = tracks.values().iterator();
        while (tracks.size() > KEPT) {
            oldest.next().release();
            oldest.remove();
        }
        return track;
    }
}

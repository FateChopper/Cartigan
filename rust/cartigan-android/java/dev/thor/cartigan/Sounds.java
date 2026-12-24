package dev.thor.cartigan;

import android.media.AudioAttributes;
import android.media.AudioFormat;
import android.media.AudioTrack;
import android.os.Handler;
import android.os.HandlerThread;

/** Plays the short sounds that Rust makes. Each is made once and then kept. */
final class Sounds {
    private final AudioTrack[] tracks = new AudioTrack[16];
    private final Handler thread;

    Sounds() {
        HandlerThread worker = new HandlerThread("sounds", android.os.Process.THREAD_PRIORITY_AUDIO);
        worker.start();
        thread = new Handler(worker.getLooper());
        thread.post(() -> {
            try {
                for (int i = 0; i < 4; i++) track(i);
            } catch (RuntimeException noAudioYet) {
                // Right after a start Android may not have audio. Playing tries again.
            }
        });
    }

    void play(int index, float loudness) {
        thread.post(() -> {
            try {
                AudioTrack track = track(index);
                if (track == null) return;
                track.stop();
                track.setPlaybackHeadPosition(0);
                track.setVolume(loudness);
                track.play();
            } catch (RuntimeException audioRestarted) {
                tracks[index] = null;
            }
        });
    }

    void close() {
        thread.post(() -> {
            for (AudioTrack track : tracks) if (track != null) track.release();
            thread.getLooper().quit();
        });
    }

    private AudioTrack track(int index) {
        if (index < 0 || index >= tracks.length) return null;
        if (tracks[index] == null) {
            short[] samples = Native.sound(index);
            if (samples == null || samples.length == 0) return null;
            AudioTrack track = new AudioTrack.Builder()
                    .setAudioAttributes(new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME)
                            .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION).build())
                    .setAudioFormat(new AudioFormat.Builder().setSampleRate(48000)
                            .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                            .setChannelMask(AudioFormat.CHANNEL_OUT_MONO).build())
                    .setTransferMode(AudioTrack.MODE_STATIC)
                    .setBufferSizeInBytes(samples.length * 2)
                    .build();
            track.write(samples, 0, samples.length);
            tracks[index] = track;
        }
        return tracks[index];
    }
}

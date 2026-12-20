package dev.thor.home;

import android.content.SharedPreferences;

/** A failed launch protects this APK. A newer APK gets one chance to recover. */
final class StartupRecord {
    private static final String NATIVE = "nativeHome";
    private static final String KEY = "opening";
    private static final String BUILD = "openingBuild";
    private final SharedPreferences prefs;
    private final long build;

    StartupRecord(SharedPreferences prefs, long build) {
        this.prefs = prefs;
        this.build = Math.max(0L, build);
    }

    // An installation preference, independent of the SD profile and crash marker.
    boolean nativeHome() {
        return prefs.getBoolean(NATIVE, false);
    }
    void nativeHome(boolean enabled) {
        prefs.edit().putBoolean(NATIVE, enabled).apply();
    }

    // Called on the worker before WebView construction. Older releases wrote
    // only KEY. A missing BUILD means legacy, while 0 means lookup failed.
    boolean needsRetry() {
        if (!prefs.getBoolean(KEY, false)) return false;
        long previous = prefs.getLong(BUILD, -1L);
        return build == 0 || previous == 0 || previous >= build;
    }

    String nextStart(boolean lightweight) {
        if (lightweight) return "Next startup · Native Home";
        return needsRetry() ? "Recovery first · Choose Retry Cartigan"
                            : "Next startup · Full library";
    }

    boolean prepare(boolean retry) {
        if (!retry && needsRetry()) return false;
        // A failed disk commit must not lock a working launcher out of Home.
        marker().commit();
        return true;
    }

    private SharedPreferences.Editor marker() {
        return prefs.edit().putBoolean(KEY, true).putLong(BUILD, build);
    }

    void drawn() { prefs.edit().remove(KEY).remove(BUILD).apply(); }
    void failed() { marker().apply(); }
}

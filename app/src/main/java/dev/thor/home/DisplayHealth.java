package dev.thor.home;

import android.content.pm.PackageInfo;
import android.webkit.RenderProcessGoneDetail;
import android.webkit.WebView;

/** In-memory startup progress for this Activity. Never collect URLs, JS output or user data. */
final class DisplayHealth {
    enum Step {
        NATIVE("Native controls ready"),
        STARTING("Starting WebView"),
        LOADING("Loading Home"),
        PAGE("Home page loaded"),
        BRIDGE("Home connected"),
        PROFILE("Profile applied"),
        FRAME("Library frame ready"),
        VISIBLE("Home displayed");

        final String text;
        Step(String text) { this.text = text; }
    }

    private Step step = Step.NATIVE;
    private String homeExit, artworkExit;
    private boolean singleDisplay, connectionTimeout, profileReadTimeout;

    void connectionTimedOut() { connectionTimeout = true; }
    boolean missedConnection() { return connectionTimeout; }
    void profileReadTimedOut() { profileReadTimeout = true; }
    boolean missedProfileRead() { return profileReadTimeout; }
    private String openingFailure;

    // A missing acknowledgement is not evidence of a renderer process crash.
    void openingFailed(boolean profileApplied) {
        openingFailure = profileApplied
                ? "Home did not confirm its first frame."
                : "Home did not confirm the profile.";
    }

    void artworkUnavailable() { singleDisplay = true; }

    // Callbacks can arrive out of order. Never regress the last completed step.
    void reached(Step next) {
        if (homeExit == null && next.ordinal() > step.ordinal()) step = next;
    }

    void setupFailed() {
        if (homeExit == null) homeExit = "setup failed";
    }

    void exited(boolean home, RenderProcessGoneDetail detail) {
        String reason = "exited";
        try {
            if (detail != null) reason = detail.didCrash() ? "crashed" : "stopped by Android";
        } catch (RuntimeException | LinkageError unavailable) {
            // Renderer disposal must still happen when the provider cannot give a reason.
        }
        if (home) homeExit = reason;
        else artworkExit = reason;
    }

    private static String field(String value) {
        if (value == null || value.isEmpty() || value.length() > 60 ||
                !value.matches("[a-zA-Z0-9._+() -]+")) return "unknown";
        return value;
    }

    // Queried only on demand. This API does not create or load a WebView.
    private static String provider() {
        try {
            PackageInfo info = WebView.getCurrentWebViewPackage();
            if (info != null)
                return field(info.packageName) + "\nWebView " + field(info.versionName);
        } catch (RuntimeException | LinkageError unavailable) {
            // A missing or disabled provider must not block native recovery.
        }
        return "WebView information unavailable";
    }

    String report(boolean interrupted) {
        String progress = interrupted ? "Previous startup interrupted" : step.text;
        StringBuilder text = new StringBuilder(progress);
        if (connectionTimeout) text.append("\nHome did not connect within 30 seconds.");
        if (profileReadTimeout) text.append("\nProfile and game index did not load within 30 seconds.");
        if (openingFailure != null) text.append('\n').append(openingFailure);
        if (singleDisplay) text.append("\nArtwork was not ready. Cartigan switched to one display.");
        if (homeExit != null) text.append("\nHome renderer ").append(homeExit);
        if (artworkExit != null) text.append("\nArtwork renderer ").append(artworkExit);
        return text.append('\n').append(provider()).toString();
    }
}

package dev.thor.home;

import android.app.Activity;
import android.content.Context;
import android.content.SharedPreferences;
import android.os.Handler;
import android.os.Looper;
import org.json.JSONException;
import org.json.JSONObject;
import java.io.File;
import java.io.IOException;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.function.BiConsumer;

/** Home checks GitHub at most once a day. Only an explicit tap can open Android's installer. */
final class AlphaUpdates {
    private static final long DAY = 86_400_000L;
    private static final ExecutorService transfers = Executors.newSingleThreadExecutor();
    private final Activity host;
    private final BiConsumer<String,String> emit;
    private final Handler main = new Handler(Looper.getMainLooper());
    private final SharedPreferences prefs;
    private final long revision;
    private final String version;
    private final boolean reviewBuild;
    private final ReleaseFeed.Channel channel;
    private final Runnable tick = this::automatic;
    private volatile boolean closed;
    private boolean foreground, working, installing;
    private String status = "Updates come from FateChopper/Cartigan on GitHub.";
    private ReleaseFeed ready;

    AlphaUpdates(Activity host, BiConsumer<String,String> emit) {
        this.host = host;
        this.emit = emit;
        prefs = host.getSharedPreferences("cartigan.updates", Context.MODE_PRIVATE);
        android.content.pm.PackageInfo app;
        try {
            app = host.getPackageManager().getPackageInfo(host.getPackageName(),0);
        } catch (android.content.pm.PackageManager.NameNotFoundException missing) {
            throw new IllegalStateException(missing);
        }
        revision = app.getLongVersionCode() - 21;
        version = app.versionName;
        String id = host.getPackageName();
        channel = ReleaseFeed.Channel.forPackage(id);
        reviewBuild = id.startsWith("dev.thor.cartiganreview");
        if (!supported()) status = "Updates are off for this build.";
        else if (reviewBuild) status = "This app checks only for Cartigan Review releases on GitHub.";
    }

    private boolean supported() { return channel != ReleaseFeed.Channel.DISABLED; }
    private boolean enabled() { return supported() && prefs.getBoolean("daily",true); }

    private void announce(boolean notify) {
        if (closed) return;
        try {
            emit.accept("updates",new JSONObject().put("version",version).put("revision",revision)
                .put("review",reviewBuild).put("supported",supported()).put("auto",enabled())
                .put("message",status).put("busy",working || installing)
                .put("ready",ready == null ? "" : ready.tag).put("notify",notify && foreground).toString());
        } catch (JSONException impossible) { throw new AssertionError(impossible); }
    }

    void resume() {
        foreground = true;
        main.removeCallbacks(tick);
        if (supported()) main.postDelayed(tick,12_000);
    }

    void pause() {
        foreground = false;
        main.removeCallbacks(tick);
    }

    void close() { pause(); closed = true; }

    private void automatic() {
        if (!foreground || closed || !enabled()) return;
        long age = System.currentTimeMillis() - prefs.getLong("last",0);
        if ((age < 0 || age >= DAY) && !working && !installing && ready == null) check();
        main.postDelayed(tick, age >= 0 && age < DAY ? DAY - age : DAY);
    }

    void action(String action) {
        if (closed) return;
        if (!supported() || "state".equals(action)) { announce(false); return; }
        if (!foreground || host.isFinishing() || !host.hasWindowFocus() || installing) return;
        if ("toggle".equals(action)) {
            prefs.edit().putBoolean("daily",!enabled()).apply();
            main.removeCallbacks(tick);
            if (enabled()) main.postDelayed(tick,1_000);
            announce(false);
        } else if (!working && "check".equals(action) && ready == null) {
            check();
        } else if (!working && "install".equals(action) && ready != null) {
            install();
        } else if (!working && "discard".equals(action)) {
            clear("Download removed.");
        }
    }

    private void check() {
        working = true;
        prefs.edit().putLong("last",System.currentTimeMillis()).apply();
        status = reviewBuild ? "Checking GitHub for a newer Review build…" : "Checking GitHub for a newer alpha…";
        announce(false);
        transfers.execute(() -> {
            if (closed) return;
            try {
                ReleaseFeed release = ReleaseFeed.latest(channel);
                if (release == null) {
                    complete(null,reviewBuild ? "No public Review build found. Try again later." :
                            "No public alpha found. Try again later.");
                } else if (release.revision <= revision) {
                    complete(null,reviewBuild ? "You have the latest Review build." : "You have the latest alpha.");
                } else {
                    main.post(() -> {
                        status = "Downloading and verifying " + release.tag + "…";
                        announce(false);
                    });
                    File file = UpdateInstaller.file(host);
                    release.download(file);
                    UpdateInstaller.verify(host,file,release.revision);
                    complete(release,release.tag + " is verified. Android will ask before installing.");
                }
            } catch (IOException | RuntimeException failure) {
                UpdateInstaller.clear(host);
                complete(null,"Could not verify a new " + (reviewBuild ? "Review build" : "alpha") +
                        ". Check your connection and try again.");
            }
        });
    }

    private void complete(ReleaseFeed release, String message) {
        main.post(() -> {
            if (closed) return;
            ready = release;
            working = false;
            status = message;
            announce(release != null);
        });
    }

    private void install() {
        try {
            installing = true;
            if (UpdateInstaller.allowed(host)) UpdateInstaller.install(host,ready.revision);
            else UpdateInstaller.permission(host);
        } catch (IOException | RuntimeException unavailable) {
            clear("Android could not start the installer. Check install permissions and try again.");
        }
    }

    private void clear(String message) {
        ready = null;
        installing = false;
        UpdateInstaller.clear(host);
        status = message;
        announce(false);
    }

    boolean result(int request, int result) {
        if (request == UpdateInstaller.PERMISSION_REQUEST) {
            installing = false;
            if (ready != null && UpdateInstaller.allowed(host)) install();
            else {
                status = "Install permission is off. The update has not been installed.";
                announce(false);
            }
        } else if (request == UpdateInstaller.INSTALL_REQUEST) {
            clear(result == Activity.RESULT_OK ? "Installation accepted." : "Installation did not complete.");
        } else return false;
        return true;
    }
}

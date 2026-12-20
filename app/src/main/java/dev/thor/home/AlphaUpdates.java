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

/** Only an explicit Install action may open Android's installer. State belongs to the main thread. */
final class AlphaUpdates {
    private static final long DAY = 86_400_000L, RETRY = 3_600_000L;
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
    private boolean foreground, pendingNotice;
    private int awaitedRequest;
    private String phase = "idle", status = "Check GitHub for an Alpha update.";
    private ReleaseFeed available, ready;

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
        if (!supported()) status = "This edition installs separately. Automatic updates are unavailable.";
        else if (reviewBuild) status = "Check GitHub for a Review update.";
    }

    private boolean supported() { return channel != ReleaseFeed.Channel.DISABLED; }
    private boolean enabled() { return supported() && prefs.getBoolean("daily",true); }
    private boolean installing() { return "installing".equals(phase); }
    private boolean busy() { return installing() || "checking".equals(phase) || "downloading".equals(phase); }

    private void show(String next, String message) {
        phase = next;
        status = message;
        announce();
    }

    private void announce() {
        if (closed || !foreground) return;
        try {
            emit.accept("updates",new JSONObject().put("version",version).put("revision",revision)
                .put("review",reviewBuild).put("supported",supported()).put("auto",enabled())
                .put("message",status).put("phase",phase).put("busy",busy())
                .put("checked",prefs.getLong("success",0))
                .put("latest",prefs.getString("published",""))
                .put("latestRevision",prefs.getInt("publishedRev",0))
                .put("available",available == null ? "" : available.tag)
                .put("ready",ready == null ? "" : ready.tag).put("notify",pendingNotice).toString());
            pendingNotice = false;
        } catch (JSONException impossible) { throw new AssertionError(impossible); }
    }

    void resume() {
        foreground = true;
        // MainActivity resumes its WebView later in this same lifecycle callback.
        main.post(() -> {
            if (closed || !foreground) return;
            if (refreshTicket()) announce();
        });
        schedule(12_000);
    }

    void pause() {
        foreground = false;
        main.removeCallbacks(tick);
    }

    void close() { pause(); closed = true; }

    private void schedule(long delay) {
        main.removeCallbacks(tick);
        if (foreground && !closed && enabled()) main.postDelayed(tick,delay);
    }

    private void automatic() {
        if (!foreground || closed || !enabled()) return;
        long now = System.currentTimeMillis();
        long delay = prefs.getLong("due",0) - now;
        // A failed connection must not consume an entire day's check.
        if (delay > 0 && delay <= DAY) schedule(delay);
        else if (busy() || ready != null) schedule(RETRY);
        else check(true);
    }

    void action(String action) {
        if (closed) return;
        if (!supported() || "state".equals(action)) {
            if (refreshTicket()) announce();
            return;
        }
        if (!foreground || host.isFinishing()) return;
        // Losing focus need not pause Home. Resolve the sheet's pending command
        // with current state only. Never queue an action for when focus returns.
        if (!host.hasWindowFocus() || busy()) {
            announce();
            return;
        }
        if ("toggle".equals(action)) {
            prefs.edit().putBoolean("daily",!enabled()).apply();
            schedule(1_000);
            announce();
        } else if ("check".equals(action) && ready == null) {
            check(false);
        } else if ("download".equals(action) && available != null) {
            download(available);
        } else if ("install".equals(action) && ready != null) {
            if (refreshTicket()) install(false);
        } else if ("discard".equals(action) && ready != null) {
            UpdateInstaller.clear(host);
            available = ready;
            ready = null;
            pendingNotice = false;
            show("available","Download removed. Your installed version is unchanged.");
        } else {
            // The selected release changed while this command was in transit.
            announce();
        }
    }

    private void check(boolean automatic) {
        available = null;
        show("checking","Checking GitHub…");
        transfers.execute(() -> {
            if (closed) return;
            try {
                ReleaseFeed.Listing result = ReleaseFeed.scan(channel);
                main.post(() -> found(result, automatic));
            } catch (ReleaseFeed.Notice notice) {
                main.post(() -> failed(notice.getMessage(), true));
            } catch (IOException | RuntimeException failure) {
                main.post(() -> failed("Could not read the release list. Try again.", true));
            }
        });
    }

    private void failed(String message, boolean check) {
        if (closed) return;
        if (check) {
            prefs.edit().putLong("due",System.currentTimeMillis()+RETRY).apply();
            schedule(RETRY);
        }
        show("failed",message);
    }

    private void found(ReleaseFeed.Listing result, boolean automatic) {
        if (closed) return;
        ReleaseFeed release = result.latest;
        long now = System.currentTimeMillis();
        prefs.edit().putLong("success",now).putLong("due",now+DAY)
             .putString("published",release == null ? "" : release.tag)
             .putInt("publishedRev",release == null ? 0 : release.revision).apply();
        schedule(DAY);
        String edition = reviewBuild ? "Review" : "Alpha";
        if (release == null || release.revision <= revision) {
            String message = release == null ? "No public " + edition + " release found."
                : release.revision < revision ? "Your build is newer than the published " + edition + "."
                : "You have the latest " + edition + ".";
            if (!reviewBuild && result.separateEdition) message += " Test and Review apps install separately.";
            show("idle",message);
            return;
        }
        available = release;
        if (automatic && enabled()) download(release);
        else show("available","An update is available. Download it to verify it before installing.");
    }

    private void download(ReleaseFeed release) {
        show("downloading","Downloading and verifying " + release.tag + "…");
        transfers.execute(() -> {
            if (closed) return;
            try {
                File file = UpdateInstaller.file(host);
                release.download(file);
                if (closed) { file.delete(); return; }
                UpdateInstaller.verify(host,file,release.revision,reviewBuild ? null : release.version()+"-alpha");
                main.post(() -> {
                    if (closed) return;
                    ready = release;
                    available = null;
                    pendingNotice = true;
                    show("ready","Verified. Android will ask before installing.");
                });
            } catch (ReleaseFeed.Notice | UpdateInstaller.Rejected issue) {
                downloadFailed(issue.getMessage());
            } catch (IOException | RuntimeException failure) {
                downloadFailed("Android could not verify the download. Try again.");
            }
        });
    }

    private void downloadFailed(String message) {
        UpdateInstaller.clear(host);
        main.post(() -> failed(message,false));
    }

    private boolean refreshTicket() {
        if (ready == null || installing() || UpdateInstaller.reusable(host,ready.revision)) return true;
        expired();
        return false;
    }

    private void expired() {
        UpdateInstaller.clear(host);
        available = ready;
        ready = null;
        pendingNotice = false;
        show("available","The download expired. Download it again to install.");
    }

    private void install(boolean returning) {
        show("installing","Waiting for Android…");
        try {
            if (UpdateInstaller.allowed(host)) {
                awaitedRequest = UpdateInstaller.INSTALL_REQUEST;
                UpdateInstaller.install(host,ready.revision);
            } else if (!returning) {
                awaitedRequest = UpdateInstaller.PERMISSION_REQUEST;
                UpdateInstaller.permission(host);
            } else retry("Install permission is off. Your download is still available.");
        } catch (IOException | RuntimeException unavailable) {
            awaitedRequest = 0;
            retry("Android could not open the installer. Check install permissions and retry.");
        }
    }

    private void retry(String message) {
        if (UpdateInstaller.renew(host,ready.revision)) show("ready",message);
        else expired();
    }

    boolean result(int request, int result) {
        if (request != UpdateInstaller.PERMISSION_REQUEST && request != UpdateInstaller.INSTALL_REQUEST)
            return false;
        if (closed || !installing() || ready == null || request != awaitedRequest) return true;
        awaitedRequest = 0;
        if (request == UpdateInstaller.PERMISSION_REQUEST) install(true);
        else if (result != Activity.RESULT_OK) retry("Installation canceled. You can retry or remove the download.");
        else {
            UpdateInstaller.clear(host);
            ready = null;
            show("idle","Android accepted the update. Reopen Cartigan to check the version.");
        }
        return true;
    }
}

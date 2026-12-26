package dev.thor.cartigan;

import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageInfo;
import android.content.pm.PackageInstaller;
import android.content.pm.PackageManager;
import android.content.pm.Signature;
import java.io.File;
import java.io.FileInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.security.GeneralSecurityException;
import java.security.MessageDigest;
import java.util.List;
import java.util.Set;
import java.util.concurrent.atomic.AtomicBoolean;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * Finds a newer build when the player asks, and hands it to Android's own installer. A file that
 * isn't whole, isn't Cartigan, isn't newer or is from another maker goes away unopened.
 */
final class Update {
    /** Early builds, and the place where they will be once they are part of the main branch. */
    private static final List<String> PLACES = List.of(
            "https://raw.githubusercontent.com/FateChopper/Cartigan/claude/project-thread-6ovkhf/downloads/",
            "https://raw.githubusercontent.com/FateChopper/Cartigan/main/downloads/");
    private static final long LARGEST = 200L << 20;

    /** A build that can be loaded. */
    private record Build(String version, String address, String sum, long size, long code) {}

    // Android can build the window again at any time, and what goes on here stays.
    private static volatile Update current;
    private static volatile Build found;
    private static final AtomicBoolean busy = new AtomicBoolean();
    /** The installation that Android was asked for last. What it says about others doesn't count. */
    private static volatile int session = -1;
    /** Android's question, for when Cartigan is in front. Main thread. */
    private static Intent question;

    private final HomeActivity activity;
    private final Runnable settled;
    private boolean front;

    Update(HomeActivity activity, Runnable settled) {
        this.activity = activity;
        this.settled = settled;
        current = this;
    }

    /** Main thread. A question never comes up over a game. */
    void front(boolean front) {
        this.front = front;
        if (front) ask(false);
    }

    void close() {
        if (current == this) current = null;
    }

    private static void settle() {
        Update now = current;
        if (now != null) now.settled.run();
    }

    private static void failed(String reason) {
        Native.updateFailed(reason, Native.now());
        settle();
    }

    void look() {
        new Thread(() -> look(activity.getApplicationContext()), "update").start();
    }

    /** Main thread. Shows Android's question once more if there is one, or loads the build. */
    void get() {
        if (question != null) {
            Native.updateLoads(100, Native.now());
            ask(true);
            return;
        }
        Build build = found;
        if (build == null) {
            look();
            return;
        }
        if (!busy.compareAndSet(false, true)) return;
        Context app = activity.getApplicationContext();
        new Thread(() -> {
            try {
                get(app, build);
            } finally {
                busy.set(false);
            }
        }, "update").start();
    }

    private Intent shown;

    private void ask(boolean again) {
        if (question == null || !front || question == shown && !again) return;
        shown = question;
        activity.startActivity(question);
    }

    private static void look(Context app) {
        boolean sure = false, unsure = false;
        Build best = null;
        try {
            long newest = own(app).getLongVersionCode();
            for (String from : PLACES) {
                Web.Answer answer = Web.get(from + "latest.json", "");
                // GitHub says so when a branch has no list.
                if (answer.status() == 404) continue;
                Build build = answer.status() == 200 ? read(from, answer.text()) : null;
                if (build == null) {
                    unsure = true;
                    continue;
                }
                sure = true;
                if (build.code <= newest) continue;
                newest = build.code;
                best = build;
            }
        } catch (PackageManager.NameNotFoundException odd) {
            unsure = true;
        }
        found = best;
        if (best != null) Native.updateFound(best.version, (int) ((best.size + 500_000) / 1_000_000), Native.now());
        else if (sure && !unsure) Native.updateFound("", 0, Native.now());
        else Native.updateFailed("The list of builds couldn't be reached.", Native.now());
        settle();
    }

    private static Build read(String from, String text) {
        try {
            JSONObject list = new JSONObject(text);
            String file = list.getString("file"), sum = list.getString("sha256");
            long size = list.getLong("size");
            if (!file.matches("Cartigan-[0-9A-Za-z.-]+\\.apk") || !sum.matches("[0-9a-f]{64}") || size <= 0 || size > LARGEST) return null;
            return new Build(list.getString("version"), from + file, sum, size, list.getLong("code"));
        } catch (JSONException odd) {
            return null;
        }
    }

    private static void get(Context app, Build build) {
        File file = new File(app.getCacheDir(), "update.apk");
        String problem;
        try {
            int[] told = {-1};
            String got = Web.file(build.address, file, build.size, part -> {
                // The last step belongs to the installer.
                int now = Math.min(99, part);
                if (now == told[0]) return;
                told[0] = now;
                Native.updateLoads(now, Native.now());
                settle();
            });
            if (got == null) problem = "The new version couldn't be loaded.";
            else if (!got.equals(build.sum)) problem = "The file wasn't whole, so it is gone again.";
            else problem = refuse(app, file);
            if (problem == null) {
                install(app, file);
                Native.updateLoads(100, Native.now());
            }
        } catch (IOException | RuntimeException | PackageManager.NameNotFoundException failed) {
            problem = "Android couldn't take the new version.";
        } finally {
            file.delete();
        }
        if (problem != null) failed(problem);
        else settle();
    }

    private static PackageInfo own(Context context) throws PackageManager.NameNotFoundException {
        return context.getPackageManager().getPackageInfo(context.getPackageName(), PackageManager.GET_SIGNING_CERTIFICATES);
    }

    /** Why this file must not be installed, or null. */
    @SuppressWarnings("deprecation")
    private static String refuse(Context app, File file) throws PackageManager.NameNotFoundException {
        PackageInfo mine = own(app);
        // Until Android 13 the maker of a file only comes with the older question.
        int asked = PackageManager.GET_SIGNING_CERTIFICATES | PackageManager.GET_SIGNATURES;
        PackageInfo other = app.getPackageManager().getPackageArchiveInfo(file.getPath(), asked);
        if (other == null || !mine.packageName.equals(other.packageName)) return "The file isn't Cartigan.";
        if (other.getLongVersionCode() <= mine.getLongVersionCode()) return "The file isn't newer.";
        Signature[] made = other.signingInfo != null ? other.signingInfo.getApkContentsSigners() : other.signatures;
        // Android never replaces an app with one from another maker. This only says so earlier.
        boolean known = made != null && made.length > 0 && mine.signingInfo != null;
        if (known && !Set.of(made).equals(Set.of(mine.signingInfo.getApkContentsSigners()))) return "The file is from another maker.";
        return null;
    }

    private static void install(Context app, File file) throws IOException {
        PackageInstaller installer = app.getPackageManager().getPackageInstaller();
        for (PackageInstaller.SessionInfo old : installer.getMySessions()) {
            if (app.getPackageName().equals(old.getAppPackageName())) abandon(installer, old.getSessionId());
        }
        PackageInstaller.SessionParams form = new PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL);
        form.setAppPackageName(app.getPackageName());
        form.setSize(file.length());
        int id = installer.createSession(form);
        try (PackageInstaller.Session open = installer.openSession(id)) {
            try (InputStream in = new FileInputStream(file); OutputStream out = open.openWrite("cartigan", 0, file.length())) {
                in.transferTo(out);
                open.fsync(out);
            }
            session = id;
            int flags = PendingIntent.FLAG_UPDATE_CURRENT | (android.os.Build.VERSION.SDK_INT >= 31 ? PendingIntent.FLAG_MUTABLE : 0);
            open.commit(PendingIntent.getBroadcast(app, id, new Intent(app, Answer.class), flags).getIntentSender());
        } catch (IOException | RuntimeException failed) {
            abandon(installer, id);
            throw failed;
        }
    }

    private static void abandon(PackageInstaller installer, int id) {
        try {
            installer.abandonSession(id);
        } catch (RuntimeException gone) {
            // It ended by itself.
        }
    }

    /** Hears what Android says about the installation. No other app can reach it. */
    public static final class Answer extends BroadcastReceiver {
        @Override public void onReceive(Context context, Intent intent) {
            if (intent.getIntExtra(PackageInstaller.EXTRA_SESSION_ID, -2) != session) return;
            int status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE);
            if (status == PackageInstaller.STATUS_PENDING_USER_ACTION) {
                @SuppressWarnings("deprecation") Intent next = intent.getParcelableExtra(Intent.EXTRA_INTENT);
                question = next;
                Update now = current;
                if (now != null) now.ask(false);
                return;
            }
            question = null;
            session = -1;
            if (status == PackageInstaller.STATUS_SUCCESS) return;
            failed(status == PackageInstaller.STATUS_FAILURE_ABORTED ? "Nothing was installed."
                    : status == PackageInstaller.STATUS_FAILURE_STORAGE ? "There isn't enough free storage."
                    : "Android didn't install the new version.");
        }
    }

    static String hex(byte[] bytes) {
        StringBuilder text = new StringBuilder();
        for (byte b : bytes) text.append(Character.forDigit(b >> 4 & 15, 16)).append(Character.forDigit(b & 15, 16));
        return text.toString();
    }

    static MessageDigest sums() throws IOException {
        try {
            return MessageDigest.getInstance("SHA-256");
        } catch (GeneralSecurityException missing) {
            throw new IOException(missing);
        }
    }
}

package dev.thor.home;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.SocketTimeoutException;
import java.net.URI;
import java.net.URISyntaxException;
import java.net.URL;
import java.net.UnknownHostException;
import java.nio.charset.StandardCharsets;
import java.security.DigestOutputStream;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Public releases only. Both operations block and belong on a worker thread. */
final class ReleaseFeed {
    private static final String REPO = "FateChopper/Cartigan";
    private static final String LATEST = "https://api.github.com/repos/" + REPO + "/releases?per_page=10";
    private static final int JSON_LIMIT = 512 * 1024;
    private static final int APK_LIMIT = 32 * 1024 * 1024;

    /** Only installed application IDs select an update channel. */
    enum Channel {
        ALPHA("", "Alpha"), REVIEW("-review", "Review"), DISABLED("", "");

        final Pattern tag;
        final String edition;

        Channel(String suffix, String edition) {
            this.tag = Pattern.compile("v([0-9]{1,5}[.][0-9]{1,5}[.][0-9]{1,5})" + suffix);
            this.edition = edition;
        }

        static Channel forPackage(String id) {
            if ("dev.thor.cartiganpreview316".equals(id)) return ALPHA;
            if ("dev.thor.cartiganreview353".equals(id)) return REVIEW;
            return DISABLED;
        }
    }

    final int revision;
    final long size;
    final String digest, tag, url;

    private ReleaseFeed(int revision, long size, String digest, String tag, String url) {
        this.revision = revision;
        this.size = size;
        this.digest = digest;
        this.tag = tag;
        this.url = url;
    }

    /** The newest compatible release and whether this listing also contains a separate edition. */
    static final class Listing {
        final ReleaseFeed latest;
        final boolean separateEdition;

        Listing(ReleaseFeed latest, boolean separateEdition) {
            this.latest = latest;
            this.separateEdition = separateEdition;
        }
    }

    static ReleaseFeed latest(Channel channel) throws IOException {
        return scan(channel).latest;
    }

    static Listing scan(Channel channel) throws IOException {
        if (channel == Channel.DISABLED) return new Listing(null, false);
        boolean separate = false;
        // A run of Test builds must not hide the Alpha. Only use our own
        // bounded page URLs, never pagination links supplied in responses.
        for (int page = 1; page <= 3; page++) {
            ByteArrayOutputStream body = new ByteArrayOutputStream();
            String url = page == 1 ? LATEST : LATEST + "&page=" + page;
            if (!fetch(url, body, JSON_LIMIT, true)) return new Listing(null, separate);
            try {
                JSONArray entries = new JSONArray(new String(body.toByteArray(), StandardCharsets.UTF_8));
                ReleaseFeed newest = null;
                String invalidVersion = null;
                for (int i = 0; i < entries.length(); i++) {
                    JSONObject entry = entries.getJSONObject(i);
                    if (!Boolean.TRUE.equals(entry.opt("prerelease")) || entry.optBoolean("draft", true)) continue;
                    String name = entry.optString("tag_name", "");
                    Matcher tag = channel.tag.matcher(name);
                    if (!tag.matches()) {
                        if (name.matches("v[0-9]{1,5}[.][0-9]{1,5}[.][0-9]{1,5}-(test|review)"))
                            separate = true;
                        continue;
                    }
                    String version = tag.group(1);
                    if (channel == Channel.REVIEW && version.matches("0+[.]0+[.]0*[0-3]")) continue;
                    try {
                        ReleaseFeed item = parse(entry, "Cartigan-" + version + "-" + channel.edition + "-R");
                        if (newest == null || item.revision > newest.revision) newest = item;
                    } catch (IOException malformed) {
                        if (invalidVersion == null || compare(version, invalidVersion) > 0) invalidVersion = version;
                    }
                }
                // Historical asset removal is harmless. Never fall back past
                // an incomplete or ambiguous current release.
                if (invalidVersion != null && (newest == null || compare(invalidVersion, newest.version()) >= 0))
                    throw new Notice("GitHub has incomplete update details. Try again later.");
                if (newest != null) return new Listing(newest, separate);
                if (entries.length() < 10) {
                    if (entries.length() != 0 && !separate && channel == Channel.ALPHA)
                        throw new Notice("No compatible Alpha release found on GitHub.");
                    break;
                }
            } catch (JSONException malformed) {
                throw new Notice("GitHub returned unreadable release details. Try again later.");
            }
        }
        return new Listing(null, separate);
    }

    String version() {
        return tag.substring(1).replace("-review", "");
    }

    private static int compare(String a, String b) {
        String[] left = a.split("[.]"), right = b.split("[.]");
        for (int i = 0; i < 3; i++) {
            int difference = Integer.compare(Integer.parseInt(left[i]), Integer.parseInt(right[i]));
            if (difference != 0) return difference;
        }
        return 0;
    }

    private static ReleaseFeed parse(JSONObject release, String prefix) throws IOException {
        String tag = release.optString("tag_name", "");
        JSONArray assets = release.optJSONArray("assets");
        if (!Boolean.FALSE.equals(release.opt("draft")) || !Boolean.TRUE.equals(release.opt("prerelease"))
                || !(release.opt("published_at") instanceof String)
                || release.optString("published_at").trim().isEmpty()
                || assets == null)
            throw new IOException("No supported Cartigan release found.");
        ReleaseFeed result = null;
        for (int i = 0; i < assets.length(); i++) {
            JSONObject asset = assets.optJSONObject(i);
            if (asset == null) continue;
            String name = asset.optString("name", "");
            if (!name.startsWith(prefix) || !name.endsWith(".apk")) continue;
            String number = name.substring(prefix.length(), name.length() - 4);
            if (!number.matches("[1-9][0-9]{0,8}")) throw new IOException("Invalid Cartigan build number.");
            int revision = Integer.parseInt(number);
            String path = "https://github.com/" + REPO + "/releases/download/" + tag + "/" + name;
            String hash = asset.optString("digest", "");
            Object length = asset.opt("size");
            if (result != null || !"uploaded".equals(asset.opt("state"))
                    || !path.equals(asset.opt("browser_download_url"))
                    || !hash.matches("sha256:[a-f0-9]{64}")
                    || !(length instanceof Integer || length instanceof Long))
                throw new IOException("Missing or invalid APK details on GitHub.");
            long size = ((Number) length).longValue();
            if (size < 1 || size > APK_LIMIT)
                throw new IOException("Unexpected size for the Cartigan update.");
            result = new ReleaseFeed(revision, size, hash.substring(7), tag, path);
        }
        if (result == null) throw new IOException("This release has no Cartigan preview APK.");
        return result;
    }

    /** Use a fresh app-private scratch file. The installer must independently verify the signer. */
    void download(File destination) throws IOException {
        MessageDigest sha;
        try {
            sha = MessageDigest.getInstance("SHA-256");
        } catch (NoSuchAlgorithmException unavailable) {
            throw new IOException("This device cannot verify updates.");
        }
        boolean verified = false;
        try {
            try (OutputStream out = new DigestOutputStream(new FileOutputStream(destination), sha)) {
                fetch(url, out, size, false);
            }
            if (destination.length() != size || !digest.equals(hex(sha.digest())))
                throw new Notice("Update verification failed. Try downloading again.");
            verified = true;
        } catch (Notice reason) {
            throw reason;
        } catch (IOException failure) {
            throw new Notice("Cannot save the update. Check available space.");
        } finally {
            if (!verified) destination.delete();
        }
    }

    private static String hex(byte[] bytes) {
        StringBuilder out = new StringBuilder(bytes.length * 2);
        for (byte value : bytes) {
            out.append(Character.forDigit((value >>> 4) & 15, 16));
            out.append(Character.forDigit(value & 15, 16));
        }
        return out.toString();
    }

    static final class Notice extends IOException {
        private Notice(String message) { super(message); }
    }

    /** Never forward a request to a host supplied by metadata. Asset redirects can
     * contain temporary credentials, so keep their URLs out of the UI and logs. */
    private static String assetRedirect(String location) throws IOException {
        if (location != null) {
            try {
                URI uri = new URI(location);
                if ("https".equals(uri.getScheme()) && uri.getFragment() == null
                        && ("release-assets.githubusercontent.com".equals(uri.getRawAuthority())
                        || "objects.githubusercontent.com".equals(uri.getRawAuthority())))
                    return location;
            } catch (URISyntaxException ignored) {
                // Reject malformed and untrusted redirects with the same message.
            }
        }
        throw new Notice("Unexpected GitHub download address.");
    }

    private static boolean fetch(String address, OutputStream out, long limit, boolean metadata)
            throws IOException {
        try {
            return transfer(address, out, limit, metadata);
        } catch (Notice reason) {
            throw reason;
        } catch (UnknownHostException offline) {
            throw new Notice("Cannot reach GitHub. Check your connection.");
        } catch (SocketTimeoutException timeout) {
            throw new Notice("GitHub timed out. Try again.");
        } catch (IOException failure) {
            throw new Notice("Transfer failed. Check your connection and available space.");
        }
    }

    private static boolean transfer(String address, OutputStream out, long limit, boolean metadata)
            throws IOException {
        long start = System.nanoTime();
        long timeout = metadata ? 30_000_000_000L : 180_000_000_000L;
        for (int hop = 0; hop < 4; hop++) {
            HttpURLConnection conn = (HttpURLConnection) new URL(address).openConnection();
            try {
                conn.setInstanceFollowRedirects(false);
                conn.setUseCaches(false);
                conn.setConnectTimeout(8000);
                conn.setReadTimeout(15000);
                conn.setRequestProperty("User-Agent", "Cartigan-Android");
                conn.setRequestProperty("Accept", metadata ? "application/vnd.github+json" : "application/octet-stream");
                conn.setRequestProperty("Accept-Encoding", "identity");
                int status = conn.getResponseCode();
                if (metadata && status == 404) return false;
                if (!metadata && (status == 301 || status == 302 || status == 303 || status == 307 || status == 308)) {
                    address = assetRedirect(conn.getHeaderField("Location"));
                    continue;
                }
                if (status == 403 || status == 429) throw new Notice("GitHub limited requests. Try later.");
                if (status != 200) throw new Notice("GitHub is unavailable. Try again later.");
                if (conn.getContentLengthLong() > limit) throw new Notice("Update response too large.");
                try (InputStream in = conn.getInputStream()) {
                    byte[] buffer = new byte[16384];
                    int count;
                    long total = 0;
                    while ((count = in.read(buffer)) != -1) {
                        total += count;
                        if (total > limit) throw new Notice("Update response too large.");
                        if (System.nanoTime() - start > timeout) throw new SocketTimeoutException();
                        if (Thread.currentThread().isInterrupted()) throw new Notice("Update cancelled.");
                        out.write(buffer, 0, count);
                    }
                }
                return true;
            } finally {
                conn.disconnect();
            }
        }
        throw new Notice("Too many GitHub redirects.");
    }
}

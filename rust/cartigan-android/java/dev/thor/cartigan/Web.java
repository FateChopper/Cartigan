package dev.thor.cartigan;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.URL;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;
import java.util.regex.Pattern;
import javax.net.ssl.HttpsURLConnection;

/** The only way out to the internet, and only to the few places below. */
final class Web {
    /** Achievements of the player's own account. The address has the key, so it leads nowhere else. */
    private static final String TROPHIES = "https://retroachievements.org/API/";
    /** The player's own Steam account, by the same rule. */
    private static final String STEAM = "https://api.steampowered.com/";
    /** Searches with the player's own key, which goes into a header. */
    private static final String GRIDS = "https://www.steamgriddb.com/api/v2/";
    /** Hands out a pass for IGDB. The key is the player's ID and secret, and goes into the body. */
    private static final String PASS = "https://id.twitch.tv/oauth2/token";
    /** Questions with that pass. What follows the question mark is the body. */
    private static final String IGDB = "https://api.igdb.com/v4/games?";
    /** Between two of them, because IGDB allows four a second. */
    private static final long GAP = 260_000_000L;
    private static final Object TURN = new Object();
    private static long asked = System.nanoTime() - GAP;
    /** Public lists and pictures, without any account. */
    private static final Pattern OPEN = Pattern.compile(
            "https://(shared\\.akamai\\.steamstatic\\.com/store_item_assets/"
            + "|video\\.akamai\\.steamstatic\\.com/store_trailers/|en\\.wikipedia\\.org/api/rest_v1/page/summary/"
            + "|api\\.steampowered\\.com/IStoreBrowseService/GetItems/v1/\\?input_json="
            + "|cdn[0-9]*\\.steamgriddb\\.com/|art\\.gametdb\\.com/|www\\.gametdb\\.com/(switch|ps3|wii)tdb\\.txt"
            + "|api\\.github\\.com/repos/libretro-thumbnails/[A-Za-z0-9_.&+-]+/git/trees/master:Named_"
            + "|media\\.retroachievements\\.org/(Badge|Images)/|images\\.igdb\\.com/igdb/image/upload/"
            + "|images\\.launchbox-app\\.com/|adb\\.arcadeitalia\\.net/(service_scraper\\.php\\?ajax=query_mame&|media/)"
            + "|musicbrainz\\.org/ws/2/release-group/\\?|coverartarchive\\.org/release-group/"
            + "|archive\\.org/download/mbid-|[a-z0-9-]+(\\.[a-z]+)?\\.archive\\.org/"
            + "|store\\.steampowered\\.com/api/storesearch/\\?"
            + "|raw\\.githubusercontent\\.com/FateChopper/Cartigan/(main|claude/project-thread-6ovkhf)/downloads/"
            + "|query\\.wikidata\\.org/sparql\\?|raw\\.githubusercontent\\.com/"
            + "(libretro/libretro-database/master/(dat|metadat)/|libretro-thumbnails/|xlenore/ps[x2]-covers/main/covers/)).+");
    /** Everything that LaunchBox knows, about 110 MB. Nothing of it is stored. */
    static final String BOOK = "https://gamesdb.launchbox-app.com/Metadata.zip";
    /** The whole book may take this long. */
    private static final long LONG_READ = 900_000_000_000L;
    private static final int LIMIT = 12 << 20;
    /** How Cartigan introduces itself. */
    private static final String NAME = "Cartigan Android";

    static {
        // Android keeps five open connections for all servers together, and a search asks more.
        System.setProperty("http.maxConnections", "16");
    }

    /** The HTTP status, or 0 without a connection, and what the server said. */
    record Answer(int status, byte[] body) {
        String text() { return new String(body, StandardCharsets.UTF_8); }
    }

    private static final byte[] NOTHING = {};
    /** Nothing was asked, because the address or the key can't be right. */
    private static final int REFUSED = 400;
    /** No answer may take longer than this, however slowly it drips in. */
    private static final long PATIENCE = 120_000_000_000L;

    private Web() {}

    /** The other picture that a file in the public collection stands for, or null for a real one. */
    private static String link(String address, byte[] body) {
        if (body.length > 400 || !address.endsWith(".png")) return null;
        String name = new String(body, StandardCharsets.UTF_8).trim();
        if (!name.endsWith(".png") || name.contains("/") || name.chars().anyMatch(Character::isISOControl)) return null;
        return address.substring(0, address.lastIndexOf('/') + 1) + android.net.Uri.encode(name);
    }

    /** A picture. Games that share one are links to each other. */
    static Answer picture(String address, String key) {
        Answer answer = get(address, key);
        for (int hops = 0; hops < 3 && answer.status() == 200; hops++) {
            address = link(address, answer.body());
            if (address == null) return answer;
            answer = get(address, key);
        }
        return answer;
    }

    private static String encoded(String text) throws IOException {
        return URLEncoder.encode(text, "UTF-8");
    }

    /** Waits until IGDB may be asked again. */
    private static void takeTurn() {
        synchronized (TURN) {
            for (long wait; (wait = asked + GAP - System.nanoTime()) > 0;) {
                android.os.SystemClock.sleep(wait / 1_000_000L + 1);
            }
            asked = System.nanoTime();
        }
    }

    /** Takes the pieces of a long text, and says if it wants more. */
    interface Reader { boolean read(byte[] piece, int size); }

    /** Reads the book without keeping it. Returns 200 at its end, or 499 if nobody wants the rest. */
    static int book(Reader reader) {
        long start = System.nanoTime();
        HttpsURLConnection line = null;
        try {
            line = (HttpsURLConnection) new URL(BOOK).openConnection();
            line.setInstanceFollowRedirects(false);
            line.setUseCaches(false);
            line.setConnectTimeout(8_000);
            line.setReadTimeout(15_000);
            line.setRequestProperty("User-Agent", NAME);
            if (line.getResponseCode() != 200) return line.getResponseCode();
            try (java.util.zip.ZipInputStream in = new java.util.zip.ZipInputStream(
                    new java.io.BufferedInputStream(line.getInputStream(), 256 * 1024))) {
                java.util.zip.ZipEntry entry = in.getNextEntry();
                while (entry != null && !entry.getName().equals("Metadata.xml")) entry = in.getNextEntry();
                if (entry == null) return 404;
                byte[] piece = new byte[256 * 1024];
                for (int size = 0, count = 0; count >= 0;) {
                    // It comes in crumbs, and every call to Rust copies the whole piece.
                    count = in.read(piece, size, piece.length - size);
                    size += Math.max(count, 0);
                    if (size < piece.length && count >= 0) continue;
                    if (size > 0 && !reader.read(piece, size)) return 499;
                    if (System.nanoTime() - start > LONG_READ) return 0;
                    size = 0;
                }
                return 200;
            }
        } catch (IOException | RuntimeException offline) {
            return 0;
        } finally {
            // The rest of the file isn't wanted, so the connection can't be used again.
            if (line != null) line.disconnect();
        }
    }

    /** Says how much is here, from 0 to 100. */
    interface Progress { void at(int part); }

    /** Loads a file of exactly this size. Returns its SHA-256, or null if it didn't come. */
    static String file(String address, java.io.File to, long size, Progress progress) {
        if (!OPEN.matcher(address).matches()) return null;
        long start = System.nanoTime();
        HttpsURLConnection line = null;
        try {
            line = (HttpsURLConnection) new URL(address).openConnection();
            line.setInstanceFollowRedirects(false);
            line.setUseCaches(false);
            line.setConnectTimeout(8_000);
            line.setReadTimeout(15_000);
            line.setRequestProperty("User-Agent", NAME);
            if (line.getResponseCode() != 200) return null;
            java.security.MessageDigest sum = Update.sums();
            long here = 0;
            try (InputStream in = line.getInputStream(); OutputStream out = new java.io.FileOutputStream(to)) {
                byte[] block = new byte[64 * 1024];
                for (int count; (count = in.read(block)) > 0;) {
                    here += count;
                    if (here > size || System.nanoTime() - start > LONG_READ) return null;
                    out.write(block, 0, count);
                    sum.update(block, 0, count);
                    progress.at((int) (here * 100 / size));
                }
            }
            return here == size ? Update.hex(sum.digest()) : null;
        } catch (IOException | RuntimeException offline) {
            return null;
        } finally {
            if (line != null) line.disconnect();
        }
    }

    static Answer get(String address, String key) {
        return get(address, key, NAME);
    }

    /** The same, for places that want to know more about who asks. */
    static Answer get(String address, String key, String name) {
        String[] pair = key.split(":", 2);
        boolean pass = address.equals(PASS) && pair.length == 2;
        boolean igdb = address.startsWith(IGDB) && pair.length == 2;
        boolean open = OPEN.matcher(address).matches();
        boolean keyed = !key.isEmpty() && address.startsWith(GRIDS);
        if (!open && !keyed && !pass && !igdb && !address.startsWith(TROPHIES) && !address.startsWith(STEAM)) return new Answer(REFUSED, NOTHING);
        long start = System.nanoTime();
        try {
            String body = null;
            if (pass) {
                body = "client_id=" + encoded(pair[0]) + "&client_secret=" + encoded(pair[1]) + "&grant_type=client_credentials";
            } else if (igdb) {
                body = address.substring(IGDB.length());
                address = IGDB.substring(0, IGDB.length() - 1);
                takeTurn();
            } else if (!key.isEmpty() && address.startsWith(TROPHIES)) {
                address += "&y=" + encoded(key);
            }
            URL place = new URL(address);
            for (int hops = 0; hops < 5; hops++) {
                HttpsURLConnection line = (HttpsURLConnection) place.openConnection();
                // An open connection saves a second or so for the next of hundreds of pictures.
                boolean reuse = false;
                try {
                    // A redirect could carry a key somewhere else, so only the open places may send on.
                    line.setInstanceFollowRedirects(false);
                    line.setUseCaches(false);
                    line.setConnectTimeout(8_000);
                    // Wikidata thinks for up to a minute about a system with many games.
                    line.setReadTimeout(place.getHost().equals("query.wikidata.org") ? 65_000 : 15_000);
                    line.setRequestProperty("User-Agent", name);
                    if (keyed) line.setRequestProperty("Authorization", "Bearer " + key);
                    if (igdb) {
                        line.setRequestProperty("Client-ID", pair[0]);
                        line.setRequestProperty("Authorization", "Bearer " + pair[1]);
                    }
                    if (body != null) {
                        // This makes it a POST.
                        line.setDoOutput(true);
                        line.setRequestProperty("Content-Type", pass ? "application/x-www-form-urlencoded" : "text/plain");
                        try (OutputStream out = line.getOutputStream()) {
                            out.write(body.getBytes(StandardCharsets.UTF_8));
                        }
                    }
                    int status = line.getResponseCode();
                    String next = line.getHeaderField("Location");
                    if (open && status >= 301 && status <= 308 && next != null) {
                        // The archive of album covers still writes http, but answers to https too.
                        if (next.startsWith("http://")) next = "https://" + next.substring(7);
                        place = new URL(place, next);
                        if (!OPEN.matcher(place.toString()).matches()) return new Answer(404, NOTHING);
                        continue;
                    }
                    if (status != 200) {
                        // What isn't read to the end can't be used for the next question.
                        try (InputStream rest = line.getErrorStream()) {
                            if (rest != null) rest.skip(16 * 1024);
                        }
                        reuse = true;
                        return new Answer(status, NOTHING);
                    }
                    try (InputStream in = line.getInputStream()) {
                        ByteArrayOutputStream said = new ByteArrayOutputStream();
                        byte[] block = new byte[16 * 1024];
                        for (int count; (count = in.read(block)) > 0;) {
                            said.write(block, 0, count);
                            if (System.nanoTime() - start > PATIENCE) return new Answer(0, NOTHING);
                            if (said.size() > LIMIT) return new Answer(413, NOTHING);
                        }
                        reuse = true;
                        return new Answer(200, said.toByteArray());
                    }
                } finally {
                    if (!reuse) line.disconnect();
                }
            }
            return new Answer(404, NOTHING);
            // Errors are never shown or logged, because the text of some has the address with the key.
        } catch (IOException offline) {
            return new Answer(0, NOTHING);
        } catch (RuntimeException impossible) {
            return new Answer(REFUSED, NOTHING);
        }
    }
}

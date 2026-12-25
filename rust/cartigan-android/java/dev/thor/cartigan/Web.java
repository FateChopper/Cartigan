package dev.thor.cartigan;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import javax.net.ssl.HttpsURLConnection;

/** The only way out to the internet. It leads to RetroAchievements and nowhere else. */
final class Web {
    private static final String ONLY = "https://retroachievements.org/API/";
    private static final int LIMIT = 1 << 20;

    /** The HTTP status, or 0 without a connection, and what the server said. */
    record Answer(int status, String body) {}

    private Web() {}

    static Answer get(String address) {
        if (!address.startsWith(ONLY)) return new Answer(0, "");
        HttpsURLConnection line = null;
        try {
            line = (HttpsURLConnection) new URL(address).openConnection();
            // A redirect could carry the key somewhere else.
            line.setInstanceFollowRedirects(false);
            line.setUseCaches(false);
            line.setConnectTimeout(8_000);
            line.setReadTimeout(10_000);
            line.setRequestProperty("User-Agent", "Cartigan Android");
            int status = line.getResponseCode();
            if (status != 200) return new Answer(status, "");
            try (InputStream in = line.getInputStream()) {
                ByteArrayOutputStream text = new ByteArrayOutputStream();
                byte[] block = new byte[16 * 1024];
                for (int count; (count = in.read(block)) > 0;) {
                    text.write(block, 0, count);
                    if (text.size() > LIMIT) return new Answer(0, "");
                }
                return new Answer(200, new String(text.toByteArray(), StandardCharsets.UTF_8));
            }
        } catch (IOException | RuntimeException offline) {
            // Never shown or logged, because the text of some errors has the address with the key.
            return new Answer(0, "");
        } finally {
            if (line != null) line.disconnect();
        }
    }
}

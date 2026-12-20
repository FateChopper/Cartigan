package dev.thor.home;

import java.io.UnsupportedEncodingException;
import java.net.URI;
import java.net.URLEncoder;
import java.util.Locale;

/** Only the native address field may turn plain words into a search. */
final class BrowserAddress {
    private BrowserAddress() {}
    private static final String ASSETS = "appassets.androidplatform.net";

    static String origin(String url) {
        if (url == null || url.indexOf('\\') >= 0) return null;
        try {
            URI uri = URI.create(url);
            String host = uri.getHost();
            if (!"https".equalsIgnoreCase(uri.getScheme()) || host == null || uri.getRawUserInfo() != null)
                return null;
            host = host.toLowerCase(Locale.ROOT);
            if (host.endsWith(".")) host = host.substring(0, host.length() - 1);
            if (host.isEmpty() || host.equals(ASSETS) || host.endsWith("." + ASSETS)) return null;
            int port = uri.getPort();
            if (port == 0 || port > 65535) return null;
            return "https://" + host + (port < 0 || port == 443 ? "" : ":" + port);
        } catch (IllegalArgumentException malformed) {
            return null;
        }
    }

    static String destination(String input) {
        String text = input.trim();
        if (text.isEmpty() || text.length() > 4096 || text.indexOf('\\') >= 0 ||
                text.startsWith("/") || text.chars().anyMatch(Character::isISOControl)) return null;
        if (text.regionMatches(true, 0, "https://", 0, 8)) {
            String url = "https://" + text.substring(8);
            return origin(url) == null ? null : url;
        }
        // Never treat an unsupported URL, a credential or a local path as a search.
        if (text.matches("^[A-Za-z][A-Za-z0-9+.-]*:.*") &&
                !text.matches("[a-zA-Z0-9.-]+[.][a-zA-Z0-9.-]+:[0-9]+([/?#].*)?")) return null;
        if (!text.contains(" ") && text.contains(".")) {
            String url = "https://" + text;
            return origin(url) == null ? null : url;
        }
        if (text.contains("@")) return null;
        try {
            return "https://duckduckgo.com/?q=" + URLEncoder.encode(text, "UTF-8");
        } catch (UnsupportedEncodingException impossible) {
            throw new AssertionError(impossible);
        }
    }
}

package dev.thor.home;

import java.util.HashMap;
import java.util.Locale;
import java.util.Map;
import java.util.regex.Pattern;

/** One directory per index. Prefer PNG, WebP, JPG, JPEG, then lexical URI order. */
final class Covers {
    private static final String[] FORMATS = {"png", "webp", "jpg", "jpeg"};
    // A scan only adds files. A lower-priority URI can never become the winner.
    private static final class Candidate {
        final int rank;
        final String uri;

        Candidate(int rank, String uri) {
            this.rank = rank;
            this.uri = uri;
        }
    }

    private final Map<String, Candidate> byStem = new HashMap<>();

    private static int rank(String name) {
        if (name == null) return -1;
        int dot = name.lastIndexOf('.');
        if (dot <= Math.max(name.lastIndexOf('/'), name.lastIndexOf('\\')) + 1) return -1;
        String ext = name.substring(dot + 1).toLowerCase(Locale.ROOT);
        for (int i = 0; i < FORMATS.length; i++) {
            if (FORMATS[i].equals(ext)) return i;
        }
        return -1;
    }

    static boolean valid(String documentId) {
        return rank(documentId) >= 0;
    }

    private static String stem(String name) {
        int dot = name.lastIndexOf('.');
        return (dot > 0 ? name.substring(0, dot) : name).toLowerCase(Locale.ROOT);
    }

    void add(String name, String uri) {
        int index = rank(name);
        if (index < 0 || uri == null || uri.isEmpty()) return;
        String key = stem(name);
        Candidate best = byStem.get(key);
        if (best == null || index < best.rank ||
                (index == best.rank && uri.compareTo(best.uri) < 0)) {
            byStem.put(key, new Candidate(index, uri));
        }
    }

    // Only fall back from a more specific ROM to a less specific sibling.
    // Never guess between regional covers or drop a disc, edition or hack.
    private static final String REGION = "(?:usa|europe|world|japan|asia|australia|brazil|canada"
            + "|china|france|germany|italy|korea|spain|taiwan|united kingdom)";
    private static final Pattern TERRITORY = Pattern.compile(REGION + "(?:, ?" + REGION + "){0,3}");
    private static final Pattern REVISION = Pattern.compile("rev(?:ision)?[.]? (?:[a-z]|[0-9]{1,3})");

    // Match only explicit language lists. A single word such as "(It)"
    // could be part of the title, and a mixed list could name an edition.
    private static final String LANGUAGE =
            "(?:en(?:-(?:us|gb|au))?|fr(?:-(?:ca|fr))?|es(?:-(?:es|mx|419))?|pt(?:-(?:br|pt))?"
            + "|zh(?:-(?:hans|hant|cn|tw|hk))?|de|it|ja|ko|nl|sv|no|fi|da|ru|pl|cs|el|tr|ar"
            + "|hu|th|vi|ro|he|id|ms)";
    private static final Pattern LANGUAGES = Pattern.compile(LANGUAGE + "(?:, ?" + LANGUAGE + "){1,19}");

    String find(String gameName) {
        if (gameName == null || gameName.isEmpty() || byStem.isEmpty()) return null;
        String key = stem(gameName);
        Candidate exact = byStem.get(key);
        if (exact != null) return exact.uri;

        // The existing index serves every probe. Limit extra work even if a
        // document provider returns a very long or deeply nested file name.
        if (key.length() > 512) return null;
        boolean region = false, revision = false, languages = false;
        while (!(region && revision && languages) && key.length() > 3) {
            int end = key.length() - 1;
            char close = key.charAt(end);
            if (close != ')' && close != ']') return null;
            int start = key.lastIndexOf(close == ')' ? '(' : '[');
            if (start < 2 || end - start > 68 || key.charAt(start - 1) != ' ') return null;
            String tag = key.substring(start + 1, end);
            if (!region && TERRITORY.matcher(tag).matches()) region = true;
            else if (!revision && REVISION.matcher(tag).matches()) revision = true;
            else if (!languages && LANGUAGES.matcher(tag).matches()) languages = true;
            else return null;
            key = key.substring(0, start).trim();
            if (key.isEmpty()) return null;
            Candidate simpler = byStem.get(key);
            if (simpler != null) return simpler.uri;
        }
        return null;
    }
}

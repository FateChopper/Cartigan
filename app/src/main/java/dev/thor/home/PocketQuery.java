package dev.thor.home;

/** Index once on the catalog worker. UI edits only fold the new search string. */
final class PocketQuery {
    private static final java.util.regex.Pattern TERM = java.util.regex.Pattern.compile("\\S+");
    private final String[] words;

    PocketQuery(String input) {
        String query = fold(input).trim();
        // An AND query needs each term once. Stream long pastes instead of
        // allocating an array of every repetition, then try longer terms first.
        java.util.regex.Matcher terms = TERM.matcher(query);
        java.util.Set<String> unique = new java.util.LinkedHashSet<>();
        while (terms.find()) unique.add(terms.group());
        words = unique.toArray(new String[0]);
        if (words.length > 1) java.util.Arrays.sort(words, (a,b) -> Integer.compare(b.length(), a.length()));
    }

    boolean empty() { return words.length == 0; }

    boolean matches(String index) {
        if (words.length == 0) return true;
        // Distinct nonempty terms each need a distinct substring of this index.
        long size = index.length();
        if (words[0].length() > size || words.length > size * (size + 1) / 2) return false;
        for (String word : words) if (!index.contains(word)) return false;
        return true;
    }

    static String fold(String text) {
        String lower = text.toLowerCase(java.util.Locale.ROOT);
        String value = java.text.Normalizer.normalize(lower, java.text.Normalizer.Form.NFD);
        StringBuilder out = new StringBuilder(value.length());
        boolean canFoldAccent = false;
        for (int i = 0; i < value.length();) {
            int c = value.codePointAt(i);
            i += Character.charCount(c);
            if (Character.getType(c) == Character.NON_SPACING_MARK) {
                if (!canFoldAccent) out.appendCodePoint(c);
                continue;
            }
            canFoldAccent = (c >= 'a' && c <= 'z') || (c >= 0x370 && c <= 0x3ff);
            if (c == 0x3c2) c = 0x3c3; // Both Greek lowercase forms of sigma.
            out.appendCodePoint(Character.isSpaceChar(c) ? ' ' : c);
        }
        return out.toString();
    }
}

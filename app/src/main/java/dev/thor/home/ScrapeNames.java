package dev.thor.home;

/** Conservative ROM name cleanup for automatic searches. Never strip arbitrary suffixes. */
final class ScrapeNames {
    private ScrapeNames() {}

    private static final String REGION = "(?:USA|U[.]S[.]A[.]|Europe|Japan|World|Australia|Canada|"
            + "Asia|Brazil|China|Korea|Taiwan|Hong Kong|France|Germany|Spain|Italy|Netherlands|"
            + "Portugal|Sweden|United Kingdom|UK|U|J|E)";
    // Only known locale tags qualify. In particular, a trailing hyphenated
    // edition or an unsupported tag invalidates the whole language group.
    private static final String LANGUAGE = "(?:En(?:-(?:US|GB|AU))?|Fr(?:-(?:CA|FR))?|"
            + "Es(?:-(?:ES|MX|419))?|Pt(?:-(?:BR|PT))?|Zh(?:-(?:Hans|Hant|CN|TW|HK))?|"
            + "De|It|Ja|Ko|Nl|Sv|No|Fi|Da|Ru|Pl|Cs|El|Tr|Ar)";
    // Some short labels also appear as words. Accept extra languages in lists only.
    private static final String LIST_ITEM = "(?:" + LANGUAGE + "|Hu|Th|Vi|Ro|He|Id|Ms)";
    private static final java.util.regex.Pattern TAG = java.util.regex.Pattern.compile(
            REGION+"(?: *, *"+REGION+")*|"+LANGUAGE+"|"+LIST_ITEM+"(?: *, *"+LIST_ITEM+")+|"
            + "Rev(?:ision)?[.]? +(?:[a-z]|[0-9]+(?:[.][0-9]+)*[a-z]?)|"
            + "(?:Disc|Disk|CD) +[0-9]+(?: +of +[0-9]+)?|!",
            java.util.regex.Pattern.CASE_INSENSITIVE);
    private static final java.util.regex.Pattern SPACES = java.util.regex.Pattern.compile("[\\p{Z}_]+");
    private static final java.util.regex.Pattern UNSAFE = java.util.regex.Pattern.compile(
            "[/\\\\\\p{Cntrl}\\u2028-\\u202e\\u2066-\\u2069]");

    // Separate the main title before moving a No-Intro / Redump sort article.
    // A hyphen inside a word is part of the title.
    private static final java.util.regex.Pattern SUBTITLE =
            java.util.regex.Pattern.compile(" \\p{Pd} | ?:");

    private static String restoreArticle(String name) {
        if (name.indexOf(',') < 0) return name;
        java.util.regex.Matcher divider = SUBTITLE.matcher(name);
        int end = divider.find() ? divider.start() : name.length();
        if (end <= 5 || !name.regionMatches(true, end - 5, ", The", 0, 5)) return name;
        return "The " + name.substring(0, end - 5).trim() + name.substring(end);
    }

    static String clean(String raw) {
        if (raw == null || raw.isEmpty() || raw.length() > 160 || UNSAFE.matcher(raw).find()) return "";
        String name = SPACES.matcher(raw).replaceAll(" ").trim();
        while (!name.isEmpty()) {
            char last = name.charAt(name.length()-1);
            if (last != ')' && last != ']') break;
            int open = name.lastIndexOf(last == ')' ? '(' : '[');
            if (open < 0 || !TAG.matcher(name.substring(open+1,name.length()-1).trim()).matches()) break;
            name = name.substring(0,open).trim();
        }
        name = restoreArticle(name);
        return name.equals(".") || name.equals("..") ? "" : name;
    }

    // Keep word boundaries, numbers, non-Latin diacritics and edition markers
    // such as +. Never fall back to a prefix, substring or first provider hit.
    static String key(String raw) {
        String title = java.text.Normalizer.normalize(clean(raw).toLowerCase(java.util.Locale.ROOT),
                java.text.Normalizer.Form.NFD);
        StringBuilder out = new StringBuilder(title.length());
        boolean latin = false, pendingSpace = false;
        for (int i = 0; i < title.length();) {
            int cp = title.codePointAt(i);
            i += Character.charCount(cp);
            if (latin && Character.getType(cp) == Character.NON_SPACING_MARK) continue;
            latin = cp >= 'a' && cp <= 'z';
            if (cp == '®' || cp == '™' || cp == '’' || cp == '\'' || cp == '‘') continue;
            if (Character.isSpaceChar(cp) || Character.getType(cp) == Character.DASH_PUNCTUATION
                    || cp == ':' || cp == ',') {
                pendingSpace = out.length() > 0;
                continue;
            }
            if (pendingSpace) out.append(' ');
            pendingSpace = false;
            out.appendCodePoint(cp);
        }
        return out.toString();
    }
}

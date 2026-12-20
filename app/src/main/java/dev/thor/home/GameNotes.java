package dev.thor.home;

import java.util.ArrayList;

/** Small, local checklist. Each saved line starts with one completion bit. */
final class GameNotes {
    static final int LIMIT = 32, LENGTH = 160;
    private final ArrayList<String> lines = new ArrayList<>();

    GameNotes(String saved) {
        if (saved == null || saved.length() > LIMIT * (LENGTH + 2)) return;
        for (String line : saved.split("\n")) {
            if (size() == LIMIT) break;
            if (line.length() < 2 || "01".indexOf(line.charAt(0)) < 0) continue;
            if (valid(line.substring(1))) lines.add(line);
        }
    }

    private static boolean valid(String value) {
        if (value.trim().isEmpty() || value.length() > LENGTH) return false;
        for (int i = 0; i < value.length(); i++) {
            char c = value.charAt(i);
            if (Character.isISOControl(c) || Character.isSurrogate(c)) return false;
        }
        return true;
    }

    String save() { return String.join("\n", lines); }
    int size() { return lines.size(); }
    String text(int i) { return lines.get(i).substring(1); }
    boolean done(int i) { return lines.get(i).charAt(0) == '1'; }

    void write(int i, String value) {
        if (i < 0 || i > size() || i == LIMIT || !valid(value)) return;
        if (i == size()) lines.add("0" + value);
        else lines.set(i, lines.get(i).charAt(0) + value);
    }

    void toggle(int i) { lines.set(i, (done(i) ? "0" : "1") + text(i)); }
    void remove(int i) { lines.remove(i); }
}

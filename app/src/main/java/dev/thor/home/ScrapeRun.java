package dev.thor.home;

// One worker per profile. The UI may change lifecycle and manual pause
// independently. A later job cannot accidentally release an earlier one.
final class ScrapeRun {
    static final String DEFAULT = "grs"; // SteamGridDB, RA recent games, Steam
    static String order(String value) {
        return value != null && value.length()==3 && value.contains("g")
                && value.contains("r") && value.contains("s") ? value : DEFAULT;
    }

    private boolean foreground = true, paused;
    private int job, processed, matched, total;
    private String method;
    private long nextUpdate;

    synchronized void begin(int ticket, int size, String name) {
        job = ticket;
        paused = false;
        total = size;
        method = name;
        processed = matched = 0;
        nextUpdate = 0;
        notifyAll();
    }

    synchronized boolean active(int ticket) { return job != 0 && job == ticket; }

    synchronized void foreground(boolean value) {
        foreground = value;
        notifyAll();
    }

    synchronized void pause(int ticket, boolean value) {
        if (!active(ticket)) return;
        paused = value;
        notifyAll();
    }

    // Only called on the worker, between requests and outside file reads.
    synchronized boolean proceed(int ticket) {
        try {
            while (active(ticket) && (!foreground || paused)) wait();
        } catch (InterruptedException stop) {
            Thread.currentThread().interrupt();
        }
        return active(ticket) && !Thread.currentThread().isInterrupted();
    }

    synchronized boolean update(int ticket, int done, int hits, long now) {
        if (!active(ticket) || done < processed || done > total) return false;
        processed = done;
        matched = hits;
        if (now < nextUpdate) return false;
        nextUpdate = now + 180;
        return true;
    }

    // Only counters, fixed labels and a final provider summary are sent.
    // No paths, queries, titles, identifiers or service credentials cross here.
    synchronized String snapshot() {
        if (job == 0) return "";
        return encode(paused ? "paused" : foreground ? "running" : "away", "");
    }

    private String encode(String state, String report) {
        return job+"\t"+state+"\t"+processed+"\t"+total+"\t"+matched+"\t"+method+"\t"+report;
    }

    synchronized String finish(int ticket, String summary) {
        if (!active(ticket)) return "";
        String report = encode("done", summary);
        stop();
        return report;
    }

    synchronized boolean stop() {
        if (job == 0) return false;
        job = 0;
        notifyAll();
        return true;
    }
}

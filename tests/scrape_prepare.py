"""JDK 17 host tests for the actual Services scrape planning and confirmation flow.
JSON, lifecycle, artwork, dialogs and both queues are doubles. No network or device.
"""
from pathlib import Path
import subprocess
import tempfile

home = Path(__file__).resolve().parents[1] / 'app/src/main/java/dev/thor/home'
src = (home / 'Services.java').read_text()


def method(signature):
    start = src.index('    ' + signature)
    return src[start:src.index('\n    }', start) + 6] + '\n'


production = ''.join(map(method, [
    'void libraryChanged()', 'private static String text(', 'private void stopFill(',
    'private void reportFill(', 'private void cancelFill(', 'private void invalidateRequests()',
]))
production += src[src.index('    private static String searchTitle('):
                  src.index('    private static JSONObject exact(')]

java = r"""
import java.util.*;
import java.util.function.*;

class PrepareTests {
    // Keep UI callbacks pending while the caller changes the library or clicks Stop.
    static boolean background;
    static class Worker extends ArrayDeque<Runnable> {
        boolean closed;
        boolean isShutdown() { return closed; }
        void execute(Runnable work) { add(work); }
        void step() {
            background=true;
            try { remove().run(); } finally { background=false; }
        }
    }
    static class UI extends ArrayDeque<Runnable> {
        boolean destroyed, finishing;
        boolean isDestroyed() { return destroyed; }
        boolean isFinishing() { return finishing; }
        void runOnUiThread(Runnable work) { add(work); }
        void step() { assert !background; remove().run(); }
    }
    static class ConsoleDialog {
        static class Builder {
            String title, positive, neutral;
            BiConsumer<Object,Integer> missing, refresh, cancel;
            Consumer<Object> back;
            boolean dismissed;
            Builder(UI a) {}
            Builder setTitle(String s) { title=s; return this; }
            Builder setMessage(String s) { return this; }
            Builder setPositiveButton(String s,BiConsumer<Object,Integer> c) {
                positive=s; missing=c; return this;
            }
            Builder setNeutralButton(String s,BiConsumer<Object,Integer> c) {
                neutral=s; refresh=c; return this;
            }
            Builder setNegativeButton(String s,BiConsumer<Object,Integer> c) {
                cancel=c; return this;
            }
            Builder setOnCancelListener(Consumer<Object> c) { back=c; return this; }
            void dismiss() { dismissed=true; }
        }
    }

    static class JSONArray extends ArrayList<JSONObject> {
        JSONArray(JSONObject... rows) { super(Arrays.asList(rows)); }
        int length() { return size(); }
        JSONObject optJSONObject(int index) { return get(index); }
    }
    static class JSONObject extends HashMap<String,Object> {
        static Map<String,JSONArray> inputs=new HashMap<>();
        static int parses;
        JSONObject() {}
        JSONObject(String payload) {
            assert background;
            parses++;
            if (!inputs.containsKey(payload)) throw new IllegalArgumentException();
            put("games",inputs.get(payload));
            put("coversOnly",payload.startsWith("covers-"));
        }
        boolean isNull(String key) { return get(key)==null; }
        boolean optBoolean(String key) { return Boolean.TRUE.equals(get(key)); }
        String optString(String key,String fallback) { return getOrDefault(key,fallback).toString(); }
        JSONArray optJSONArray(String key) { return (JSONArray)get(key); }
    }
    static String id(int n) { return String.format(Locale.ROOT,"rom-01234567-1234-5678-abcd-%012x",n); }
    static JSONObject game(int n,String title,boolean meta,boolean locked) {
        JSONObject o=new JSONObject();
        o.put("id",id(n)); o.put("title",title); o.put("system","GBA");
        o.put("hasMetadata",meta); o.put("locked",locked);
        return o;
    }
    static class Storage {
        Object profile=new Object();
        int reads;
        Object profileIdentity() { return profile; }
        boolean hasArt(String id) {
            assert background;
            reads++;
            return Set.of(id(9),id(3),id(6)).contains(id);
        }
        boolean protectedArt(String id) {
            assert background;
            return Set.of(id(3),id(6)).contains(id);
        }
    }
    static class Local {
        List<JSONArray> opened=new ArrayList<>();
        void fill(JSONArray games) { assert !background; opened.add(games); }
        void libraryChanged() {}
    }
    final UI a=new UI();
    final Worker worker=new Worker();
    final Storage storage=new Storage();
    final Local local=new Local();
    boolean busy, filling, artworkConfigured=true;
    ScrapeRun scrape = new ScrapeRun();
    String sourceOrder, report="";
    BiConsumer<String,String> event=(type,data)->{assert type.equals("scrapeRun");report=data;};
    void sendScrape(){event.accept("scrapeRun",scrape.snapshot());}
    java.util.concurrent.Future<?> activeScrape;
    int generation, libraryVersion, reviews;
    String message="";
    ConsoleDialog.Builder dialog;
    void status(String s) { assert !background; message=s; }
    void show(ConsoleDialog.Builder builder) {
        assert !background;
        if (dialog!=null) dialog.dismiss();
        dialog=builder;
        if (dialog.missing!=null) reviews++;
    }
    static class ServiceKeys { enum Goal { SCRAPE } }
    Runnable resume;
    void keys(ServiceKeys.Goal goal,Runnable start) { resume=start; }
    Map<String,Scrape> started;
    boolean refreshed;
    void startFill(Map<String,Scrape> batch,boolean refresh,Object profile) {
        assert !background && started==null && profile==storage.profile;
        started=batch; refreshed=refresh;
    }
""" + production + r"""
    void idle() {
        assert !busy && !filling && worker.isEmpty() && a.isEmpty();
    }
    void noOutput() {
        assert started==null && local.opened.isEmpty() && reviews==0;
    }

    static class Pending extends java.util.concurrent.FutureTask<Void> {
        int cancellations;
        Pending() { super(()->{ throw new AssertionError("cancelled worker ran"); },null); }
        public boolean cancel(boolean interrupt) {
            assert interrupt;
            cancellations++;
            return super.cancel(interrupt);
        }
    }
    void cancelWorker(int cause) {
        prepare("games",false);
        int ticket=generation;
        Pending pending=new Pending();
        activeScrape=pending;
        scrape.begin(ticket,2,"By title");
        cancelFill(ticket-1);
        reportFill(ticket-1,storage.profile,"By title","stale");
        assert activeScrape==pending && !pending.isCancelled() && busy && filling;
        Object profile=storage.profile;
        switch(cause) {
            case 0 -> cancelFill(ticket);
            case 1 -> libraryChanged();
            case 2 -> reportFill(ticket,profile,"By title","complete");
            case 3 -> {
                storage.profile=new Object();
                reportFill(ticket,profile,"By system","stale");
            }
        }
        assert activeScrape==null && pending.isCancelled() && generation!=ticket;
        assert (cause==2) == report.endsWith("complete");
        assert dialog.dismissed;
        pending.run();
        cancelFill(ticket);
        reportFill(ticket,profile,"By title","stale");
        assert pending.cancellations==1;
        worker.step();
        idle(); noOutput();
    }

    void selection(boolean refresh) {
        prepare("games",false);
        assert busy && filling && worker.size()==1 && a.isEmpty() && storage.reads==0;
        worker.step();
        assert busy && filling && a.size()==1 && storage.reads==5;
        noOutput();
        a.step();
        idle();
        assert reviews==1 && started==null && !dialog.dismissed;
        assert dialog.positive.equals("Missing only (3)") && dialog.neutral.equals("Refresh (4)");
        (refresh ? dialog.refresh : dialog.missing).accept(null,0);
        assert started!=null && refreshed==refresh;
        List<String> order=refresh ? List.of(id(9),id(7),id(3),id(2)) : List.of(id(7),id(3),id(2));
        assert new ArrayList<>(started.keySet()).equals(order);
        assert started.get(id(7)).title.equals("Vale") && started.get(id(7)).system.equals("GBA");
        assert started.get(id(7)).art && started.get(id(7)).metadata;
        assert !started.get(id(3)).art && started.get(id(3)).metadata;
        assert started.get(id(2)).art && !started.get(id(2)).metadata;
        if (refresh) assert started.get(id(9)).art && started.get(id(9)).metadata;
    }

    void cancelled(boolean localMode,boolean back) {
        int parses=JSONObject.parses;
        prepare("games",localMode);
        if (back) dialog.back.accept(null); else dialog.cancel.accept(null,0);
        assert dialog.dismissed;
        worker.step();
        idle(); noOutput();
        assert JSONObject.parses==parses && storage.reads==0;
    }

    void stale(boolean localMode,int cause) {
        prepare("games",localMode);
        if (cause==0) storage.profile=new Object();
        worker.step();
        switch (cause) {
            case 1 -> storage.profile=new Object();
            case 2 -> libraryVersion++;
            case 3 -> a.destroyed=true;
            case 4 -> a.finishing=true;
            case 5 -> libraryChanged();
        }
        a.step();
        idle(); noOutput();
        assert dialog.dismissed;
    }

    void overlap(String first) {
        prepare(first,false);
        var old=dialog;
        prepare("games",true);
        assert dialog==old && worker.size()==1 && !message.isEmpty();
        worker.step();
        old.cancel.accept(null,0);
        prepare("games",true);
        var current=dialog;
        old.back.accept(null);
        a.step(); // Old completion must not clear the new busy flag or dialog.
        assert busy && filling && dialog==current && !dialog.dismissed;
        noOutput();
        worker.step(); a.step();
        idle();
        assert local.opened.equals(List.of(JSONObject.inputs.get("games")));
        assert started==null && reviews==0 && dialog.dismissed;
    }

    void staleReview() {
        prepare("games",false); worker.step(); a.step();
        var old=dialog;
        prepare("games",false); worker.step(); a.step();
        old.refresh.accept(null,0);
        old.missing.accept(null,0);
        assert started==null && reviews==2;
        dialog.refresh.accept(null,0);
        assert refreshed && started.size()==4;
    }

    void changedAtKeys(boolean profile) {
        artworkConfigured=false;
        prepare("games",false); worker.step(); a.step();
        dialog.refresh.accept(null,0);
        assert resume!=null && started==null;
        if (profile) storage.profile=new Object(); else libraryChanged();
        resume.run();
        assert started==null && !message.isEmpty();
    }

    void invalid(String input,boolean localMode) {
        prepare(input,localMode); worker.step(); a.step();
        idle(); noOutput();
        assert !message.isEmpty() && dialog.dismissed;
    }

    void artworkOnly() {
        JSONObject.inputs.put("covers-gaps",JSONObject.inputs.get("games"));
        JSONObject.inputs.put("covers-complete",JSONObject.inputs.get("complete"));
        prepare("covers-complete",false); worker.step(); a.step();
        idle(); noOutput();
        assert message.contains("No missing covers");
        prepare("covers-gaps",false); worker.step(); a.step();
        assert dialog.positive.equals("Find covers (2)") && dialog.refresh==null;
        dialog.missing.accept(null,0);
        assert !refreshed && started.keySet().equals(Set.of(id(7),id(2)));
        for (Scrape row: started.values()) assert row.art && !row.metadata;
    }

    void preconditions() {
        storage.profile=null;
        prepare("games",false); idle();
        storage.profile=new Object(); worker.closed=true;
        prepare("games",true); idle();
        assert dialog==null;
        worker.closed=false;
        prepare("complete",false); worker.step(); a.step();
        assert dialog.positive.equals("Missing only (0)");
        dialog.missing.accept(null,0);
        assert started==null && !message.isEmpty();
    }

    public static void main(String[] args) {
        JSONObject bad=game(4,"Bad ID",false,false);
        bad.put("id","private/file.bin");
        JSONObject complete=game(9,"Auto",true,false);
        JSONObject protectedGame=game(6,"Locked local",true,true);
        JSONObject.inputs.put("games",new JSONArray(complete,null,bad,game(7,"Vale (USA)",false,false),
                game(3,"Local",false,false),protectedGame,game(2,"Locked",true,true),
                game(5,"../hidden",false,false)));
        JSONObject.inputs.put("complete",new JSONArray(complete));
        JSONObject.inputs.put("protected",new JSONArray(protectedGame,bad,null));
        JSONObject.inputs.put("empty",new JSONArray());
        JSONObject.inputs.put("missing",null);
        for (boolean mode : List.of(false,true)) {
            new PrepareTests().selection(mode);
            new PrepareTests().cancelled(mode,false);
            new PrepareTests().cancelled(mode,true);
            for (int i=0; i<6; i++) new PrepareTests().stale(mode,i);
            new PrepareTests().invalid("malformed",mode);
            new PrepareTests().invalid("missing",mode);
            new PrepareTests().changedAtKeys(mode);
        }
        new PrepareTests().invalid("protected",false);
        new PrepareTests().invalid("empty",false);
        new PrepareTests().overlap("games");
        new PrepareTests().overlap("malformed");
        for (int i=0; i<4; i++) new PrepareTests().cancelWorker(i);
        new PrepareTests().staleReview();
        new PrepareTests().preconditions();
        new PrepareTests().artworkOnly();
        System.out.println("Scrape planning passed. Worker and UI queues, cancellation, stale results, local imports, ordered choices and invalid input verified.");
    }
}
""" + (home / 'ScrapeNames.java').read_text().split('package dev.thor.home;', 1)[1]

java += (home / 'ScrapeRun.java').read_text().split('package dev.thor.home;',1)[1]
with tempfile.TemporaryDirectory() as tmp:
    test = Path(tmp) / 'PrepareTests.java'
    test.write_text(java)
    subprocess.run(['java', '-ea', '--source', '17', test], check=True)

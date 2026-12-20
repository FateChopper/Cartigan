"""Exercise real scrape grouping, publishing and storage guards on a JDK 17 host.
The UI and disk queues are deterministic. No HTTP, credentials or Android SDK.
"""
from pathlib import Path
import subprocess
import tempfile

home = Path(__file__).resolve().parents[1] / 'app/src/main/java/dev/thor/home'
services = (home / 'Services.java').read_text()
storage = (home / 'Storage.java').read_text()


def extract(src, start, end):
    i = src.index('    ' + start)
    return src[i:src.index('    ' + end, i)]


java = r"""
package org.json;
import java.util.*;
import java.util.function.BiConsumer;

class PublishTests {
    static class UI {
        boolean destroyed, finishing;
        Queue<Runnable> work = new ArrayDeque<>();
        boolean isDestroyed() { return destroyed; }
        boolean isFinishing() { return finishing; }
        void runOnUiThread(Runnable r) { work.add(r); }
        void drain() { while (!work.isEmpty()) work.remove().run(); }
    }

    static class Folder extends HashMap<String,byte[]> {
        boolean has(String key) { return containsKey(key); }
    }

    static class Storage {
        Folder current = new Folder(), presented = current;
        Queue<Runnable> writer = new ArrayDeque<>();
        Map<String,String> adjacent = new HashMap<>();
        List<String> saves = new ArrayList<>();
        String hash(String id) { return id; }
        void queue(Queue<Runnable> q, String name, Runnable r) { q.add(r); }
        void drain() { while (!writer.isEmpty()) writer.remove().run(); }
        void emit(String name, String id) {
            assert name.equals("artSaved");
            saves.add(id);
        }
""" + extract(storage, 'Object profileIdentity()', 'private SharedPreferences prefs') + extract(
    storage, 'void saveAutomatic(', '// Call from an I/O worker') + r"""
    }
    UI a = new UI();
    Storage storage = new Storage();
    int generation = 21;
    List<Map<String,Object>> events = new ArrayList<>();
    BiConsumer<String,String> event = (name, payload) -> {
        assert name.equals("metadata");
        events.add(JSONObject.saved.get(payload));
    };
""" + extract(services, 'private static final class Scrape ', 'void prepare(String json,boolean importFiles)') + extract(
    services, 'private static final class Match ', 'private byte[] fallback') + extract(
    services, 'private void publish(', 'private void startFill(') + r"""

    final byte[] image = {10,12,13};
    final byte[] original = {3,1,4};
    final Scrape both = new Scrape("both","Vale","GB",false,false,false,false,false);
    final Match match = new Match();
    PublishTests() throws Exception {
        match.record("Steam","Vale",42L,"request-id",946684800L);
    }

    void group() {
        Scrape details = new Scrape("details","Vale","GB",false,false,true,true,false);
        Scrape cover = new Scrape("cover","vale","GB",true,true,false,false,false);
        Scrape other = new Scrape("other","Vale","GBA",false,false,false,false,false);
        var groups = plan(List.of(details,cover,both,other));
        assert groups.size()==2;
        Lookup first = groups.iterator().next();
        assert first.request == cover && first.members.equals(List.of(details,cover,both));
        for (Scrape member : first.members)
            publish(member,match,image,false,generation,storage.profileIdentity());
        assert events.isEmpty() && storage.writer.isEmpty();
        a.drain();
        assert events.size()==2;
        for (int i=0; i<2; i++) {
            assert events.get(i).equals(Map.of("id",i==0?"details":"both","source","Steam",
                    "sourceId",42L,"title","Vale","year",2000)) : events;
        }
        assert JSONObject.saved.get(match.metadata).get("id").equals("request-id");
        storage.drain();
        assert storage.saves.equals(List.of("cover","both"));
        assert storage.current.equals(Map.of("auto-cover.bin",image,"auto-both.bin",image));
        assert Arrays.equals(image,new byte[]{10,12,13});
    }

    void cancelled(int reason) {
        publish(both,match,image,false,generation,storage.profileIdentity());
        assert a.work.size()==1;
        switch (reason) {
            case 0 -> generation++;
            case 1 -> storage.current = storage.presented = new Folder();
            case 2 -> storage.presented = null;
            case 3 -> a.destroyed = true;
            case 4 -> a.finishing = true;
            default -> throw new AssertionError();
        }
        a.drain();
        assert events.isEmpty() && storage.writer.isEmpty() : reason;
    }

    void partial() {
        publish(both,new Match(),null,false,generation,storage.current);
        Match invalid = new Match();
        invalid.metadata = "malformed";
        publish(both,invalid,image,false,generation,storage.current);
        assert a.work.isEmpty();
        publish(both,match,null,false,generation,storage.current);
        a.drain();
        assert events.size()==1 && storage.writer.isEmpty();
        publish(both,new Match(),image,false,generation,storage.current);
        a.drain();
        storage.drain();
        assert events.size()==1 && storage.saves.equals(List.of("both"));
    }

    void edits(boolean refresh) {
        Folder f = storage.current;
        Scrape locked = new Scrape("locked","Vale","GB",true,true,true,true,refresh);
        publish(locked,match,image,refresh,generation,f);
        assert a.work.isEmpty();
        for (String id : List.of("manual","adjacent","auto")) {
            Scrape row = new Scrape(id,"Vale","GB",true,true,false,false,refresh);
            publish(row,match,image,refresh,generation,f);
        }
        a.drain();
        assert events.isEmpty() && storage.writer.size()==3;
        // These changes arrive after the UI callback, before the queued writes.
        f.put("art-manual.bin",original);
        storage.adjacent.put("adjacent","local.jpg");
        f.put("auto-auto.bin",original);
        storage.drain();
        assert f.equals(Map.of("art-manual.bin",original,"auto-auto.bin",refresh?image:original));
        assert storage.saves.equals(refresh?List.of("auto"):List.of());
        publish(both,match,image,refresh,generation,f);
        a.drain();
        assert storage.writer.size()==1;
        storage.current = storage.presented = new Folder();
        storage.drain();
        assert !f.has("auto-both.bin") && storage.current.isEmpty();
    }

    public static void main(String[] args) throws Exception {
        new PublishTests().group();
        new PublishTests().partial();
        for (int i=0; i<5; i++) new PublishTests().cancelled(i);
        new PublishTests().edits(false);
        new PublishTests().edits(true);
        System.out.println("Scrape publish passed. Per-ROM recipients, partial results, stale UI work, late edits and profile switches verified.");
    }
}

// Immutable snapshots model the JSON serialization boundary, without a JSON dependency.
class JSONException extends Exception {}
class JSONObject {
    static Map<String,Map<String,Object>> saved = new HashMap<>();
    final Map<String,Object> fields = new HashMap<>();
    JSONObject() {}
    JSONObject(String payload) throws JSONException {
        if (!saved.containsKey(payload)) throw new JSONException();
        fields.putAll(saved.get(payload));
    }
    JSONObject put(String key,Object value) { fields.put(key,value); return this; }
    public String toString() {
        String token = "object-" + saved.size();
        saved.put(token,Map.copyOf(fields));
        return token;
    }
}
"""
with tempfile.TemporaryDirectory() as tmp:
    test = Path(tmp) / 'PublishTests.java'
    test.write_text(java)
    subprocess.run(['java', '-ea', '--source', '17', test], check=True)

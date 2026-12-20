"""Exercise the production Steam 404 recovery with scripted network/JSON doubles."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess

source = (Path(__file__).resolve().parents[1] / 'app/src/main/java/dev/thor/home/Services.java').read_text()
start = source.index('    private byte[] steamCover(')
end = source.index('    private void stopFill(',start)
assert 'return steamCover(app,ticket);' in source[:start]
assert 'code == 404' in source and 'new ServiceError("No matching result")' in source

test = r"""
import java.util.*;
import java.io.IOException;
class SteamTest {
    static class JSONObject extends HashMap<String,Object> {
        JSONObject add(String key, Object value){put(key,value);return this;}
        JSONObject optJSONObject(String key){return get(key) instanceof JSONObject o ? o : null;}
        JSONArray optJSONArray(String key){return get(key) instanceof JSONArray a ? a : null;}
        int optInt(String key,int value){return get(key) instanceof Number n ? n.intValue() : value;}
        long optLong(String key,long value){return get(key) instanceof Number n ? n.longValue() : value;}
        String optString(String key,String value){return get(key) instanceof String s ? s : value;}
    }
    record JSONArray(JSONObject... entries) {
        int length(){return entries.length;}
        JSONObject optJSONObject(int index){return entries[index];}
    }
    static class Uri { static String encode(String text){return text;} }
    static class ServiceError extends IOException { ServiceError(String msg){super(msg);} }
    static final String CDN = "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/1867240/";
    static final String DIRECT = "library_600x900.jpg";
    static final String PORTRAIT = "31dd6ce5538a3064749d769527656f9002a382b0/library_capsule_2x.jpg";
    static final String LOOKUP = "https://api.steampowered.com/IStoreBrowseService/GetItems/v1/?input_json="
            + "{\"ids\":[{\"appid\":1867240}],\"context\":{\"language\":\"english\",\"country_code\":\"US\"},"
            + "\"data_request\":{\"include_assets\":true}}";
    static final String MISS = "No matching result";
    final JSONObject assets = new JSONObject().add("library_capsule_2x",PORTRAIT).add("library_capsule","library_capsule.jpg");
    final JSONObject entry = new JSONObject().add("success",1).add("item_type",0)
            .add("id",1867240).add("appid",1867240).add("assets",assets);
    final JSONObject response = new JSONObject().add("store_items",new JSONArray(entry));
    final List<String> calls = new ArrayList<>();
    int generation = 1;
    String fail;
    boolean cancelOnMiss, cancelOnLookup;
    JSONObject json(String url,String token) {
        assert token == null && url.equals(LOOKUP);
        calls.add("lookup");
        if (cancelOnLookup) generation++;
        return new JSONObject().add("response",response);
    }
    byte[] coverBytes(String url) throws IOException {
        assert url.startsWith(CDN);
        String path = url.substring(CDN.length());
        calls.add(path);
        if (calls.size()==1 && fail!=null) {
            if (cancelOnMiss) generation++;
            throw new ServiceError(fail);
        }
        return new byte[]{1};
    }
""" + source[start:end] + r"""
    void run() throws Exception {
        assert steamCover(-1,1)==null && steamCover(0x100000000L,1)==null && steamCover(1867240,2)==null;
        assert calls.isEmpty();
        assert steamCover(1867240,1)!=null && calls.equals(List.of(DIRECT));
        for (String problem : List.of("Rate limit reached.","Access denied.")) {
            calls.clear(); fail=problem;
            try { steamCover(1867240,1); throw new AssertionError(); }
            catch (ServiceError e) {assert problem.equals(e.getMessage());}
            assert calls.equals(List.of(DIRECT));
        }
        calls.clear(); fail=MISS;
        assert steamCover(1867240,1)!=null && calls.equals(List.of(DIRECT,"lookup",PORTRAIT));
        calls.clear(); cancelOnMiss=true;
        assert steamCover(1867240,1)==null && calls.equals(List.of(DIRECT));
        calls.clear(); cancelOnMiss=false; cancelOnLookup=true;
        assert steamCover(1867240,2)==null && calls.equals(List.of(DIRECT,"lookup"));
        calls.clear(); cancelOnLookup=false;
        assets.remove("library_capsule_2x");
        assert steamCover(1867240,3)!=null && calls.equals(List.of(DIRECT,"lookup","library_capsule.jpg"));
        calls.clear(); assets.put("library_capsule",DIRECT);
        assert steamCover(1867240,3)==null && calls.equals(List.of(DIRECT,"lookup"));
        for (String bad : List.of("../../library_capsule.jpg","https://example.com/library_capsule.jpg",
                "library_capsule.jpg?param=1","//third.party","/library_capsule.jpg","%2flibrary_capsule.jpg",
                "header.jpg","x".repeat(40)+"/library_capsule.jpg","b".repeat(39)+"/library_capsule.jpg")) {
            assets.put("library_capsule",bad);
            assert steamCapsule(response,1867240)==null : bad;
        }
        assets.put("library_capsule","b52322f78cbdc7e6c267d873056abba7916f7ff3/library_600x900.jpg");
        assert steamCapsule(response,1867240)!=null;
        for (String key : List.of("success","id","appid","item_type","assets")) {
            Object original = entry.put(key,15);
            assert steamCapsule(response,1867240)==null : key;
            entry.put(key,original);
        }
        assert steamCapsule(null,1867240)==null && steamCapsule(response,440)==null;
        response.put("store_items",new JSONArray(entry,entry));
        assert steamCapsule(response,1867240)==null;
    }
    public static void main(String[] args) throws Exception {
        new SteamTest().run();
        System.out.println("PASS Steam direct hit, 404 recovery, fallback size, asset identity, cancellation and bounded requests");
    }
}
"""
with TemporaryDirectory() as tmp:
    path = Path(tmp)/'SteamTest.java'
    path.write_text(test)
    subprocess.run(['java','-ea','--source','17',path],check=True)

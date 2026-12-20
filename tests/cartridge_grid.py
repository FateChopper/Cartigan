"""Run actual automatic cover selection against synthetic provider data."""
from pathlib import Path
import subprocess
import tempfile

home = Path(__file__).resolve().parents[1] / "app/src/main/java/dev/thor/home"
src = (home / "Services.java").read_text()
start = src.index("    private static int sampleSize(")
end = src.index("\n    }", src.index("    private static boolean safeCover(")) + 6
assert "String url = cartridgeGrid(art);" in src
assert "bounds.inSampleSize = sampleSize(side, maxSide);" in src
java = """
import java.util.*;
class GridTest {
    static final String CDN = "https://cdn2.steamgriddb.com/";
    static class JSONArray {
        final Object[] values;
        JSONArray(Object... rows){values = rows;}
        int length(){return values.length;}
        JSONObject optJSONObject(int i){return values[i] instanceof JSONObject j ? j : null;}
    }
    static class JSONObject extends HashMap<String,Object> {
        int optInt(String key){return get(key) instanceof Integer n ? n : 0;}
        String optString(String key,String value){return get(key) instanceof String s ? s : value;}
        boolean optBoolean(String key){return Boolean.TRUE.equals(get(key));}
    }
""" + src[start:end] + """
    static JSONObject image(int w,int h,String name,String... flags) {
        JSONObject row = new JSONObject();
        row.put("url", CDN + name);
        row.put("width", w);
        row.put("height", h);
        for(String flag : flags) row.put(flag, true);
        return row;
    }
    static void expect(String name,Object... rows){
        String picked = cartridgeGrid(new JSONArray(rows));
        assert picked.equals(name.isEmpty() ? "" : CDN + name) : picked;
    }
    public static void main(String[] args) {
        JSONObject thumb = image(64,64,"thumb"), square = image(512,512,"square");
        JSONObject full = image(1024,1024,"full"), portrait = image(600,900,"portrait");
        expect("square", thumb, portrait, full, square);
        expect("square", square, full, thumb, portrait);
        expect("portrait", thumb, portrait);
        expect("full", portrait, full);
        expect("square", square, image(512,512,"tie"));
        expect("portrait", portrait, image(600,900,"tie"));
        expect("thumb", thumb);
        expect("portrait", image(720,1180,"scaled"), portrait);
        expect("portrait", image(1200,1800,"larger"), portrait);
        JSONObject foreign = image(512,512,"foreign");
        foreign.put("url","https://cdn2.steamgriddb.com.invalid/foreign");
        expect("portrait", null, "malformed", new JSONObject(), foreign, image(512,512,"a","nsfw"),
                image(512,512,"b","humor"), image(512,512,"c","epilepsy"), portrait);
        expect("", image(0,0,"zero"), image(4097,4097,"huge"), image(700,200,"wide"),
                image(100,1000,"strip"), foreign, image(-1,200,"negative"));
        expect("");
        assert sampleSize(1024,1024) == 1 && sampleSize(2048,1024) == 2;
        assert sampleSize(4096,1024) == 4 && sampleSize(1920,1920) == 1;
        System.out.println("PASS automatic grid quality, stable ties, decoder bounds and unsafe rows");
    }
}
"""
with tempfile.TemporaryDirectory() as tmp:
    test = Path(tmp) / "GridTest.java"
    test.write_text(java)
    subprocess.run(["javac", "--release", "17", str(test)], check=True)
    subprocess.run(["java", "-ea", "-cp", tmp, "GridTest"], check=True)

"""Run the real release client offline with ORG_JSON_JAR (org.json:json:20250517).

Set R352_RELEASE_FEED to ReleaseFeed.java from the published v0.0.3 source
archive to exercise the same upgrade against the installed alpha client.
"""
from pathlib import Path
import os
import subprocess
import tempfile

src = Path(__file__).resolve().parents[1] / 'app/src/main/java/dev/thor/home/ReleaseFeed.java'
jar = Path(os.getenv('ORG_JSON_JAR', Path(os.environ.get('ANDROID_HOME', '.')) / 'orgjson.jar'))
if not jar.is_file():
    raise SystemExit('Set ORG_JSON_JAR to the local org.json:json:20250517 JAR')

shared = r'''
package dev.thor.home;
import java.io.*;
import java.net.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import org.json.*;

public class Check {
    static final String API = "https://api.github.com/repos/FateChopper/Cartigan/releases?per_page=10";
    static final String NAME = "Cartigan-0.0.1-Alpha-R350.apk";
    static final String APK = "https://github.com/FateChopper/Cartigan/releases/download/v0.0.1/" + NAME;
    static final String CDN = "https://release-assets.githubusercontent.com/path?x=confidential";
    static final String DIGEST = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    static final File path = new File("scratch.apk");
    static final Deque<Reply> replies = new ArrayDeque<>();
    static int opened, disconnected, checks;
    record Reply(String url, int status, String body) {}

    static class Mock extends HttpURLConnection {
        final Reply reply;
        Mock(URL url) {
            super(url);
            opened++;
            reply = replies.remove();
            assert reply.url().equals(url.toString()) : "Unexpected request";
        }
        public boolean usingProxy() { return false; }
        public void connect() {}
        public void disconnect() { disconnected++; }
        public String getHeaderField(String name) {
            return "Location".equalsIgnoreCase(name) ? reply.body() : null;
        }
        public int getResponseCode() throws IOException {
            assert !getInstanceFollowRedirects() && !getUseCaches();
            assert getReadTimeout() > 0 && getConnectTimeout() > 0;
            assert "identity".equals(getRequestProperty("Accept-Encoding"));
            assert getRequestProperty("User-Agent").startsWith("Cartigan");
            assert getRequestProperty("Authorization") == null;
            if (reply.status() == -1) throw new UnknownHostException("confidential");
            if (reply.status() == -2) throw new SocketTimeoutException("confidential");
            if (reply.status() == -3) throw new IOException("confidential");
            return reply.status();
        }
        public InputStream getInputStream() {
            return new ByteArrayInputStream(reply.body().getBytes(StandardCharsets.UTF_8));
        }
    }

    static void add(String url, int status, String body) {
        replies.add(new Reply(url, status, body));
    }
    static JSONObject asset() {
        return new JSONObject().put("size", 3).put("digest", "sha256:" + DIGEST)
            .put("name", NAME).put("state", "uploaded").put("browser_download_url", APK);
    }
    static JSONObject info() {
        return new JSONObject().put("tag_name", "v0.0.1").put("draft", false).put("prerelease", true)
            .put("published_at", "2026-12-20T18:00:00Z")
            .put("assets", new JSONArray().put(new JSONObject().put("name", "sources.zip")).put(asset()));
    }
    interface Attempt { void run() throws IOException; }
    static void rejects(Attempt action) throws IOException {
        try {
            action.run();
            throw new AssertionError("Unsafe response accepted");
        } catch (IOException expected) {
            assert !expected.getMessage().isEmpty() && !expected.getMessage().contains("confidential");
            assert !path.exists() && replies.isEmpty();
            checks++;
        }
    }
    static void invalid(Object entry) throws IOException {
        add(API, 200, "["+entry+"]");
        rejects(Check::latestAlpha);
    }
    static JSONObject withAsset(JSONObject asset) {
        return info().put("assets", new JSONArray().put(asset));
    }

    static ReleaseFeed latestAlpha() throws IOException {
        return ALPHA_LOOKUP;
    }
    static JSONObject apk(String tag, String name) {
        return asset().put("name", name).put("browser_download_url",
            "https://github.com/FateChopper/Cartigan/releases/download/" + tag + "/" + name);
    }
    static void upgradeTo004() throws IOException {
        String tag = "v0.0.4";
        String name = "Cartigan-0.0.4-Alpha-R355.apk";
        String url = "https://github.com/FateChopper/Cartigan/releases/download/v0.0.4/" + name;
        JSONObject previous = withAsset(apk("v0.0.3", "Cartigan-0.0.3-Alpha-R352.apk"))
            .put("tag_name", "v0.0.3");
        JSONArray assets = new JSONArray().put(new JSONObject().put("name", "Cartigan-0.0.4-Source.zip"));
        for (String other : List.of("Cartigan-R355-Test.apk", "Cartigan-0.0.4-Test-R355.apk",
                                    "Cartigan-0.0.4-Review-R355.apk")) {
            // A test or review build cannot pass even under the correct alpha tag.
            invalid(withAsset(apk(tag, other)).put("tag_name", tag));
            invalid(withAsset(apk(tag, other).put("name", name)).put("tag_name", tag));
            assets.put(apk(tag, other));
        }
        JSONObject current = info().put("tag_name", tag).put("assets", assets.put(apk(tag, name)));
        JSONObject separate = withAsset(apk("v0.0.4-test", "Cartigan-0.0.4-Test-R355.apk"))
            .put("tag_name", "v0.0.4-test");
        // The separate Test release is already public and may come first.
        add(API, 200, new JSONArray().put(separate).put(previous).toString());
        assert latestAlpha().revision == 352;
        for (boolean newestFirst : new boolean[]{true, false}) {
            add(API, 200, new JSONArray().put(separate).put(newestFirst ? current : previous)
                .put(newestFirst ? previous : current).toString());
            ReleaseFeed upgrade = latestAlpha();
            assert upgrade != null && upgrade.revision == 355 && upgrade.tag.equals(tag);
            assert upgrade.url.equals(url) && upgrade.digest.equals(DIGEST) && upgrade.size == 3;
        }
        assert replies.isEmpty() && opened == disconnected;
        System.out.println("PASS v0.0.3 to v0.0.4 alpha, exact R355 APK, Test and Review excluded");
    }

    public static void main(String[] args) throws Exception {
        URL.setURLStreamHandlerFactory(scheme -> new URLStreamHandler() {
            protected URLConnection openConnection(URL url) {
                assert "https".equals(scheme);
                return new Mock(url);
            }
        });
        upgradeTo004();
'''

current_tests = r'''
        var review = ReleaseFeed.Channel.forPackage("dev.thor.cartiganreview353");
        var alpha = ReleaseFeed.Channel.forPackage("dev.thor.cartiganpreview316");
        assert review == ReleaseFeed.Channel.REVIEW && alpha == ReleaseFeed.Channel.ALPHA;
        // Separate channels can fill the first page. Never trust external pagination URLs.
        JSONArray otherBuilds = new JSONArray();
        for (int i=0; i<10; i++) otherBuilds.put(info().put("tag_name","v0.0."+i+"-test"));
        add(API,200,otherBuilds.toString());
        add(API+"&page=2",200,new JSONArray().put(info()).toString());
        ReleaseFeed.Listing listing = ReleaseFeed.scan(alpha);
        assert listing.separateEdition && listing.latest.revision==350;
        add(API,200,otherBuilds.toString());
        add(API+"&page=2",200,otherBuilds.toString());
        add(API+"&page=3",200,otherBuilds.toString());
        assert ReleaseFeed.scan(alpha).latest==null && replies.isEmpty();
        // 0.0.5 follows 0.0.4. Both use the original Alpha channel.
        JSONObject alpha4=withAsset(apk("v0.0.4","Cartigan-0.0.4-Alpha-R355.apk")).put("tag_name","v0.0.4");
        JSONObject alpha5=withAsset(apk("v0.0.5","Cartigan-0.0.5-Alpha-R356.apk")).put("tag_name","v0.0.5");
        for (boolean order : new boolean[]{true,false}) {
            add(API,200,new JSONArray().put(order?alpha4:alpha5).put(order?alpha5:alpha4).toString());
            ReleaseFeed upgrade=ReleaseFeed.latest(alpha);
            assert upgrade.revision==356 && upgrade.version().equals("0.0.5");
        }
        // Missing historical assets cannot suppress a valid later release.
        JSONObject old=info().put("tag_name","v0.0.3").put("assets",new JSONArray());
        add(API,200,new JSONArray().put(alpha4).put(old).toString());
        assert ReleaseFeed.latest(alpha).revision==355;
        for (String bad : List.of("v0.0.4","v0.0.5","v0.0.10","v0.1.0")) {
            add(API,200,new JSONArray().put(old.put("tag_name",bad)).put(alpha4).toString());
            rejects(Check::latestAlpha);
        }
        System.out.println("PASS bounded pagination, separate editions, incomplete assets and Alpha R355 to R356");
        for(String other : List.of("dev.thor.cartiganreview354", "dev.thor.cartigantest", "dev.thor.cartiganreview353.debug")){
            assert ReleaseFeed.latest(ReleaseFeed.Channel.forPackage(other)) == null;
        }
        String name = "Cartigan-0.0.4-Review-R355.apk";
        String url = APK.replace("v0.0.1/","v0.0.4-review/").replace(NAME,name);
        JSONObject candidate = info().put("tag_name", "v0.0.4-review");
        candidate.getJSONArray("assets").getJSONObject(1).put("name",name).put("browser_download_url",url);
        String mixed = new JSONArray().put(candidate).put(info()).toString();
        add(API,200,mixed);
        assert ReleaseFeed.latest(alpha).revision == 350;
        add(API,200,mixed);
        ReleaseFeed test = ReleaseFeed.latest(review);
        assert test.revision == 355 && test.url.equals(url);
        add(API,200,"["+info()+"]");
        assert ReleaseFeed.latest(review) == null;
        add(API,200,"["+info().put("tag_name","v0.0.4-review")+"]");
        rejects(() -> ReleaseFeed.latest(review));
        add(API,200,"["+candidate.put("tag_name","v0.0.4")+"]");
        rejects(() -> ReleaseFeed.latest(alpha));
        add(API,200,"["+candidate.put("tag_name","v0.0.5-review").put("draft",true)+"]");
        assert ReleaseFeed.latest(review) == null;
        add(API, 404, "");
        assert ReleaseFeed.latest(ReleaseFeed.Channel.ALPHA) == null;
        for (int status : new int[]{302,403,429,500,-1,-2,-3}) {
            add(API, status, "confidential");
            rejects(() -> ReleaseFeed.latest(ReleaseFeed.Channel.ALPHA));
        }
        invalid("bad json");
        invalid("x".repeat(524289));
        for (String key : List.of("draft","prerelease")) {
            invalid(info().put(key, key.equals("draft")));
            invalid(info().put(key, "false"));
        }
        invalid(info().put("published_at", JSONObject.NULL));
        invalid(info().put("tag_name", "r0"));
        invalid(info().put("tag_name", "R349-beta"));
        invalid(info().put("tag_name", "v9999999999"));
        invalid(info().put("assets", new JSONArray().put(asset()).put(asset())));
        invalid(withAsset(asset().put("name", "Other.apk")));
        invalid(withAsset(asset().put("state", "open")));
        invalid(withAsset(asset().put("browser_download_url", APK.replace("FateChopper", "someone"))));
        invalid(withAsset(asset().put("browser_download_url", APK + "?untrusted")));
        invalid(withAsset(asset().put("digest", JSONObject.NULL)));
        invalid(withAsset(asset().put("digest", "sha1:" + DIGEST)));
        for (Object value : List.of(0,-2,33554433L,3.1,"3"))
            invalid(withAsset(asset().put("size", value)));
        add(API,200,"[]");
        assert ReleaseFeed.latest(ReleaseFeed.Channel.ALPHA)==null;
        add(API,200,new JSONArray().put(info().put("prerelease",false)).put(info()).toString());
        ReleaseFeed release = ReleaseFeed.latest(ReleaseFeed.Channel.ALPHA);
        assert release.revision == 350 && release.size == 3 && release.digest.equals(DIGEST);
        // The first upgrade must work in either API order and skip source archives.
        String nextName = "Cartigan-0.0.2-Alpha-R351.apk";
        String nextURL = APK.replace("v0.0.1/", "v0.0.2/").replace(NAME, nextName);
        JSONObject next = info().put("tag_name", "v0.0.2");
        next.getJSONArray("assets").getJSONObject(1)
            .put("name", nextName).put("browser_download_url", nextURL);
        for (boolean newestFirst : new boolean[]{false, true}) {
            add(API,200,new JSONArray().put(newestFirst ? next : info())
                    .put(newestFirst ? info() : next).toString());
            ReleaseFeed update = ReleaseFeed.latest(ReleaseFeed.Channel.ALPHA);
            assert update.revision == 351 && update.tag.equals("v0.0.2") && update.url.equals(nextURL);
        }
        for (String redirect : List.of("https://other.invalid/path", "http://objects.githubusercontent.com/",
                "//objects.githubusercontent.com/", "https://objects.githubusercontent.com:8080/",
                "https://objects.githubusercontent.com@other.invalid/", "https://user@objects.githubusercontent.com/",
                "https://objects.githubusercontent.com.other.invalid/", "https://objects.githubusercontent.com/#x")) {
            add(APK,302,redirect);
            rejects(() -> release.download(path));
        }
        add(APK,302,CDN);
        for (int i=0; i<3; i++) add(CDN,307,CDN);
        rejects(() -> release.download(path));
        for (String body : List.of("", "ab", "abcx", "bad")) {
            add(APK,200,body);
            rejects(() -> release.download(path));
        }
        add(APK,302,CDN);
        add(CDN,-3,"");
        rejects(() -> release.download(path));
        add(APK,302,CDN);
        add(CDN,200,"abc");
        release.download(path);
        assert Files.readString(path.toPath()).equals("abc") && replies.isEmpty();
        assert disconnected == opened;
        System.out.println("PASS release details, no release, verified APK redirect, " + checks
            + " rejected mutations and failures, " + disconnected + " mocked requests closed");
    }
}
'''

def run(source, lookup, extra_tests):
    with tempfile.TemporaryDirectory() as temp:
        check = Path(temp) / "Check.java"
        check.write_text(shared.replace("ALPHA_LOOKUP", lookup) + extra_tests)
        subprocess.run(["javac", "--release", "17", "-cp", str(jar.resolve()), "-d", temp,
                        str(source), str(check)], check=True)
        subprocess.run(["java", "-ea", "-cp", os.pathsep.join([temp, str(jar.resolve())]),
                        "dev.thor.home.Check"], cwd=temp, check=True)


if "R352_RELEASE_FEED" in os.environ:
    print("Testing installed R352 release client", flush=True)
    run(Path(os.environ["R352_RELEASE_FEED"]), "ReleaseFeed.latest()", "    }\n}\n")
print("Testing current release client", flush=True)
run(src, "ReleaseFeed.latest(ReleaseFeed.Channel.ALPHA)", current_tests)

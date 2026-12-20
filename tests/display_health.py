"""Exercise the exact native status helper with unavailable, late and lost providers."""
from pathlib import Path
import subprocess
import tempfile

java = Path(__file__).resolve().parents[1] / "app/src/main/java/dev/thor/home"
src = (java / "DisplayHealth.java").read_text()
body = src[src.index("final class DisplayHealth"):]
assert all(token not in src for token in ("SharedPreferences", "Log.", "new WebView(", "getUrl(", "Throwable"))
host = (java / "MainActivity.java").read_text()
assert "String displayReport()" in host and "displayHealth.report(interrupted)" in host
loss = host[host.index("boolean onRenderProcessGone("):host.index("public void onPageFinished(")]
assert loss.index("displayHealth.exited(") < loss.index("rendererGone(view);")
for phase in ("STARTING", "LOADING", "PAGE", "BRIDGE", "PROFILE", "FRAME", "VISIBLE"):
    assert "displayHealth.reached(DisplayHealth.Step." + phase + ");" in host
stubs = """
class PackageInfo {
    String packageName = "com.android.webview", versionName = "101.0.4951.61";
}
class WebView {
    static PackageInfo provider;
    static int fault;
    static PackageInfo getCurrentWebViewPackage() {
        if (fault == 1) throw new SecurityException();
        if (fault == 2) throw new NoClassDefFoundError();
        return provider;
    }
}
interface RenderProcessGoneDetail { boolean didCrash(); }
"""
test = """
class Check {
    public static void main(String[] args) {
        DisplayHealth h = new DisplayHealth();
        assert h.report(true).contains("Previous startup interrupted");
        assert h.report(false).contains("information unavailable");
        WebView.provider = new PackageInfo();
        h.reached(DisplayHealth.Step.PROFILE);
        h.reached(DisplayHealth.Step.PAGE);
        h.exited(false, () -> false);
        h.reached(DisplayHealth.Step.FRAME);
        h.exited(true, () -> true);
        h.reached(DisplayHealth.Step.VISIBLE);
        String report = h.report(false);
        assert report.startsWith("Library frame ready");
        assert report.contains("Home renderer crashed");
        assert report.contains("Artwork renderer stopped by Android");
        assert report.contains("com.android.webview") && report.contains("101.0.4951.61");
        WebView.provider.versionName = "unexpected" + (char)10 + "line";
        assert h.report(false).contains("WebView unknown");
        h = new DisplayHealth();
        h.reached(DisplayHealth.Step.STARTING);
        h.setupFailed();
        for(int i=1;i<=2;i++) {
            WebView.fault = i;
            assert h.report(false).contains("setup failed") && h.report(false).contains("unavailable");
        }
        h = new DisplayHealth();
        h.exited(true, () -> { throw new IllegalStateException(); });
        assert h.report(false).contains("Home renderer exited");
        h = new DisplayHealth();
        assert !h.missedConnection();
        h.connectionTimedOut();
        assert h.missedConnection();
        assert h.report(false).contains("did not connect within 30 seconds.");
        assert !h.report(false).contains("crashed") && !h.report(false).contains("profile");
        h = new DisplayHealth();
        h.reached(DisplayHealth.Step.BRIDGE);
        assert !h.missedProfileRead();
        h.profileReadTimedOut();
        assert h.missedProfileRead() && !h.missedConnection();
        String late = h.report(false);
        assert late.startsWith("Home connected") && late.contains("Profile and game index did not load within 30 seconds.");
        assert !late.contains("renderer") && !late.contains("did not confirm");
        h = new DisplayHealth();
        h.openingFailed(false);
        assert h.report(false).contains("did not confirm the profile.");
        assert !h.report(false).contains("crashed");
        h = new DisplayHealth();
        h.artworkUnavailable();
        h.reached(DisplayHealth.Step.VISIBLE);
        assert h.report(false).startsWith("Home displayed");
        assert h.report(false).contains("switched to one display.");
        assert !h.report(false).contains("renderer");
        h = new DisplayHealth();
        h.openingFailed(true);
        assert h.report(false).contains("did not confirm its first frame.");
        assert !h.report(false).contains("profile");
        System.out.println("PASS separate profile, first frame and artwork fallback messages");
        System.out.println("PASS native display diagnostics, phase order, separate renderer exits, provider failure and privacy");
    }
}
"""
with tempfile.TemporaryDirectory() as temp:
    p = Path(temp) / "Check.java"
    p.write_text(stubs + body + test)
    subprocess.run(["javac", "--release", "17", str(p)], check=True)
    subprocess.run(["java", "-ea", "-cp", temp, "Check"], check=True)

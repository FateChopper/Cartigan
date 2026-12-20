"""Offline Java address policy, browser input routing and Android isolation checks."""
from pathlib import Path
import subprocess
import tempfile
import xml.etree.ElementTree as ET

main = Path(__file__).resolve().parents[1] / 'app/src/main'
src = main / 'java/dev/thor/home'
browser = (src / 'BrowserActivity.java').read_text()
manifest = ET.parse(main / 'AndroidManifest.xml')
a = '{http://schemas.android.com/apk/res/android}'
entry = next(node for node in manifest.iter('activity')
             if node.get(a + 'name') == 'dev.thor.home.BrowserActivity')
assert entry.get(a + 'exported') == 'false' and entry.get(a + 'process') == ':browser'
assert not entry.findall('intent-filter')
assert browser.index('setDataDirectorySuffix(') < browser.index('new WebView(')
for blocked in ['addJavascriptInterface(', 'evaluateJavascript(', 'getIntent()', 'loadData(',
                'startActivity(', 'AccessibilityService', 'getTextBeforeCursor(']:
    assert blocked not in browser, blocked
for required in ['setAllowFileAccess(false)', 'setAllowContentAccess(false)', 'MIXED_CONTENT_NEVER_ALLOW',
                 'setAcceptThirdPartyCookies(web, false)', 'setGeolocationEnabled(false)', 'request.deny()',
                 'trustedLowerPanel(', 'FLAG_NOT_FOCUSABLE', 'FLAG_SECURE', 'unregisterDisplayListener(this)']:
    assert required in browser, required
assert browser.count('web.loadUrl(') == 1
assert browser.index('BrowserAddress.destination(') < browser.index('web.loadUrl(target)')
assert 'dismissPanel();' in browser.split('void onPause()')[1].split('super.onPause()')[0]

# Compile the actual key handler against small, deterministic editor doubles.
keys = browser[browser.index('    @Override public void key('):browser.index('    private void syncPanel(')]
host = r"""
package dev.thor.home;
interface Target { void key(String token); }
class KeyEvent {
    final int action, code;
    static final int ACTION_DOWN=0, ACTION_UP=1, KEYCODE_DEL=67,
                     KEYCODE_DPAD_LEFT=21, KEYCODE_DPAD_RIGHT=22, KEYCODE_ENTER=66;
    KeyEvent(int a,int c) {action=a;code=c;}
}
class EditorInfo {
    static final int IME_MASK_ACTION=255, IME_ACTION_NONE=1, IME_FLAG_NO_ENTER_ACTION=1<<30;
    int imeOptions;
}
class InputConnection {
    String value="";
    int action=-1, last=-1;
    void commitText(String text,int n){value+=text;}
    void sendKeyEvent(KeyEvent e){if(e.action==1)last=e.code;}
    boolean performEditorAction(int a){action=a;return true;}
}
class Field {
    StringBuilder text=new StringBuilder("abc");
    boolean focused=true;
    int options;
    InputConnection conn=new InputConnection();
    int getSelectionStart(){return 3;}
    int getSelectionEnd(){return 0;}
    StringBuilder getText(){return text;}
    boolean hasFocus(){return focused;}
    void dispatchKeyEvent(KeyEvent e){conn.sendKeyEvent(e);}
    InputConnection onCreateInputConnection(EditorInfo info){info.imeOptions=options;return conn;}
}
class Checks implements Target {
    Object deck=new Object();
    Field web=new Field(), address=new Field();
    boolean editing=true, navigating, active=true, warning;
    boolean editing(){return editing;}
    boolean hasWindowFocus(){return active;}
    void navigate(){navigating=true;}
    void notice(String message){warning=true;}
""" + keys + r"""
    public static void main(String[] args) {
        for (String invalid : new String[]{"", "   ", "http://insecure.test", "file:///sdcard/test",
               "content://local/item", "data:text/html,hello", "javascript:alert(1)", "intent://app.test",
               "https://appassets.androidplatform.net/source", "https://APPASSETS.androidplatform.net./",
               "https://x.appassets.androidplatform.net", "https://name:pass@example.com", "https://",
               "https://example.com:65536", "https://example.test\\@unsafe", "//example.test", "/sdcard/a",
               "https://host\n.test", "x".repeat(4097)}) {
            assert BrowserAddress.destination(invalid)==null:invalid;
            assert BrowserAddress.origin(invalid)==null:invalid;
        }
        assert "https://example.org/a?q=2".equals(BrowserAddress.destination(" example.org/a?q=2 "));
        assert "https://example.org:8040".equals(BrowserAddress.origin("HTTPS://Example.org:8040/a?private"));
        assert "https://example.org".equals(BrowserAddress.origin("https://Example.org:443/query#anchor"));
        assert "https://duckduckgo.com/?q=1+%2B+2".equals(BrowserAddress.destination("1 + 2"));
        Checks c=new Checks();
        c.key("z");c.key("@delete");c.key("@enter");
        assert c.address.text.toString().equals("z")&&c.address.conn.last==67&&c.navigating;
        assert c.web.conn.value.isEmpty();
        c.editing=false;
        c.key("α");c.key("@left");assert c.web.conn.last==21;
        c.key("@right");assert c.web.conn.last==22;
        c.key("@enter");assert c.web.conn.last==66;
        c.web.options=3;c.key("@enter");assert c.web.conn.action==3;
        c.web.focused=false;c.key("x");c.web.focused=true;
        c.active=false;c.key("y");c.active=true;
        assert c.web.conn.value.equals("α");
        c.web.conn=null;c.key("z");assert c.warning;
    }
}
"""
with tempfile.TemporaryDirectory() as directory:
    test = Path(directory) / 'Checks.java'
    test.write_text(host)
    subprocess.run(['javac', '--release', '17', '-d', directory, src / 'BrowserAddress.java', test], check=True)
    subprocess.run(['java', '-ea', '-cp', directory, 'dev.thor.home.Checks'], check=True)
print('PASS browser URL policy, local editor routing, focus loss, manifest and WebView isolation')

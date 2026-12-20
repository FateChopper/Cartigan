"""Run the real service-key callbacks in a JDK 17 test double. No Android session or network."""
from pathlib import Path
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
java = root / 'app/src/main/java/dev/thor/home'
ui = (java / 'ServiceKeys.java').read_text()
services = (java / 'Services.java').read_text()
assert 'services.setPalette(p.optString("accent"),p.optBoolean("dark",false))' in (java / 'MainActivity.java').read_text()
# Share the launcher silhouette and the in-game companion typeface.
main = root / 'app/src/main'
assert 'android:icon="@drawable/brand"' in (main / 'AndroidManifest.xml').read_text()
assert (main / 'res/drawable-nodpi/brand.webp').read_bytes() == (main / 'assets/brand.webp').read_bytes()
assert 'emblem.setImageResource(host.getApplicationInfo().icon)' in ui
assert 'emblem.setColorFilter(paper, PorterDuff.Mode.SRC_IN)' in ui
assert 'emblem.setBackground(plate(accent, accent,' in ui and 'contrast(tone, paper) < 4.5' in ui
assert 'new Mark(0)' not in ui and (main / 'res/font/nunito_bold.ttf').is_file()
for control in ('label', 'edit', 'button'):
    assert control + '.setTypeface(NativeType.round(getContext()))' in ui
print('PASS service emblem, high-contrast tint and companion typography')
for required in ['FLAG_SECURE', 'TYPE_TEXT_VARIATION_PASSWORD', 'IME_FLAG_NO_PERSONALIZED_LEARNING',
                 'IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS', 'setSaveEnabled(false)',
                 'IMPORTANT_FOR_CONTENT_CAPTURE_NO_EXCLUDE_DESCENDANTS', 'setSaveFromParentEnabled(false)',
                 'SOFT_INPUT_ADJUST_RESIZE', 'WindowInsets.Type.ime()', 'KEYCODE_BUTTON_B',
                 'KEYCODE_BUTTON_A', 'KEYCODE_DPAD_UP', 'KEYCODE_DPAD_DOWN', 'IME_ACTION_DONE',
                 'grid.getText().clear()', 'api.getText().clear()', 'user.getText().clear()']:
    assert required in ui, required
assert 'gridKey, true)' in ui and 'webKey, true)' in ui
assert ui.count('accept.accept(') == 1
assert 'back.setOnClickListener(v -> cancel())' in ui
for banned in ['WebView', 'SharedPreferences', 'ClipboardManager', 'System.out', 'Log.', 'evaluateJavascript']:
    assert banned not in ui.split('final class ServiceKeys',1)[1], banned

def region(start, end):
    return services[services.index(start):services.index(end, services.index(start))]

keys = region('    private void keys(ServiceKeys.Goal goal, Runnable resume)', '    private static String text(JSONObject')
clear = region('    private void clear() {', '    void close() {')
fill = region('    private void confirmFill(', '    private static JSONObject exact')
mock = """
import java.util.Map;
class KeyChecks {
    static class ServiceKeys {
        enum Goal {SESSION,SCRAPE,COVERS,PROFILE}
        interface Apply {void accept(String a, String b, String c);}
        final Goal goal;
        final String artwork,player,api;
        Apply commit;
        java.util.function.Consumer<ServiceKeys> dismissed;
        ServiceKeys(Object a, Goal goal, String color, boolean dark, String grid, String user, String key, Apply accept) {
            this.goal = goal;
            artwork=grid; player=user; api=key;
            commit = accept;
        }
        void setOnDismissListener(java.util.function.Consumer<ServiceKeys> cb){dismissed=cb;}
        void show(){}
        void dismiss(){dismissed.accept(this);}
    }
    String grid="",username="",ra="",accent;
    static class Scrape {}
    boolean dark,busy,finishing;
    int resumed,keyRequest,libraryVersion,fills;
    void startFill(Map<String,Scrape> batch, boolean refresh, Object owner){
        check(owner==profile);fills++;
    }
    void scrape(){confirmFill(Map.of("game",new Scrape()),false,libraryVersion,profile);}
    ServiceKeys keyForm,dialog;
    KeyChecks a=this,storage=this,worker=this;
    Object profile=new Object();
    Object profileIdentity(){return profile;}
    boolean isShutdown(){return false;}
    boolean isFinishing(){return finishing;}
    boolean isDestroyed(){return false;}
    void status(String message){check(message.equals("Session updated"));}
    void invalidateRequests(){}
    static void check(boolean value){if(!value)throw new AssertionError();}
""" + keys + clear + fill + """
    boolean artworkConfigured;
    void apply(String art,String player,String token){
        ServiceKeys form=keyForm;
        form.dismiss();
        form.commit.accept(art,player,token);
    }
    void scope(){
        keys(ServiceKeys.Goal.PROFILE, ()->resumed++);
        apply("hidden","player","achievements");
        check(resumed==1 && grid.isEmpty() && !artworkConfigured);
        scrape();
        check(fills==0 && keyForm.goal==ServiceKeys.Goal.SCRAPE);
        check(keyForm.artwork.isEmpty() && keyForm.player.equals("player") && keyForm.api.equals("achievements"));
        keyForm.dismiss();
        scrape();
        check(fills==0 && keyForm.goal==ServiceKeys.Goal.SCRAPE);
        apply("","player","achievements");
        check(fills==1 && artworkConfigured);
        scrape();
        check(fills==2 && keyForm==null);
        keys(ServiceKeys.Goal.COVERS, ()->resumed++);
        check(keyForm.player.isEmpty() && keyForm.api.isEmpty());
        apply("cover","hidden","hidden");
        check(username.equals("player") && ra.equals("achievements"));
        keys(ServiceKeys.Goal.PROFILE, ()->resumed++);
        check(keyForm.artwork.isEmpty());
        apply("hidden","other","updated");
        check(grid.equals("cover") && username.equals("other") && ra.equals("updated"));
        scrape();
        check(fills==3 && keyForm==null);
        clear();
        scrape();
        check(fills==3 && keyForm.goal==ServiceKeys.Goal.SCRAPE);
        check(keyForm.artwork.isEmpty() && keyForm.player.isEmpty() && keyForm.api.isEmpty());
    }
    void revocation(){
        keys(ServiceKeys.Goal.SESSION, ()->resumed++);
        ServiceKeys forgotten=keyForm;
        clear(); // Forget, with no profile change.
        forgotten.commit.accept("old","old","old");
        check(grid.isEmpty() && username.isEmpty() && ra.isEmpty() && resumed==0);
        keys(ServiceKeys.Goal.SESSION, ()->resumed++);
        ServiceKeys prior=keyForm;
        prior.dismiss();
        keys(ServiceKeys.Goal.SESSION, ()->resumed++);
        prior.commit.accept("old","old","old");
        check(resumed==0 && grid.isEmpty());
        ServiceKeys active=keyForm;
        apply("new","current","current");
        active.commit.accept("duplicate","late","late");
        check(resumed==1 && grid.equals("new") && username.equals("current"));
        keys(ServiceKeys.Goal.SESSION, ()->resumed++);
        finishing=true;
        apply("late","late","late");
        check(resumed==1 && grid.equals("new") && username.equals("current"));
    }
    void run(){
        new KeyChecks().scope();
        new KeyChecks().revocation();
        keys(ServiceKeys.Goal.SESSION, null);
        ServiceKeys first=keyForm;
        keys(ServiceKeys.Goal.SESSION, null);
        check(first==keyForm);
        first.dismiss();
        check(!artworkConfigured && grid.isEmpty() && keyForm==null);
        keys(ServiceKeys.Goal.SCRAPE, ()->resumed++);
        ServiceKeys active=keyForm;
        active.dismiss();
        active.commit.accept("dummy-art","dummy-player","dummy-web");
        check(artworkConfigured && resumed==1 && grid.equals("dummy-art") && ra.equals("dummy-web"));
        keys(ServiceKeys.Goal.SESSION, null);
        keyForm.dismiss();
        check(username.equals("dummy-player") && grid.equals("dummy-art"));
        keys(ServiceKeys.Goal.SCRAPE, ()->resumed++);
        ServiceKeys previous=keyForm;
        profile=new Object();
        clear();
        previous.commit.accept("stale","stale","stale");
        check(!artworkConfigured && resumed==1 && keyForm==null && grid.isEmpty() && username.isEmpty() && ra.isEmpty());
    }
    public static void main(String[] args){new KeyChecks().run();}
}
"""
with tempfile.TemporaryDirectory() as tmp:
    check = Path(tmp) / 'KeyChecks.java'
    check.write_text(mock)
    subprocess.run(['java', '--source', '17', str(check)], check=True)
print('PASS native key editor privacy flags, cancel, submit, single-service isolation, first scrape, forget, late callbacks and profile switch')

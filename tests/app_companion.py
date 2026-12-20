"""Exercise native companion admission and app-icon fallback with a fake package manager."""
from pathlib import Path
import subprocess
import tempfile

src = Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
activity = (src/'MainActivity.java').read_text()
policy = activity[activity.index('    private static boolean companionFor'):activity.index('    // ACTION_BATTERY_CHANGED')]
cover = activity[activity.index('    private Bitmap loadImage('):activity.index('    private void card(')]
for prefix in ('android.graphics.drawable.', 'android.graphics.', 'android.content.pm.PackageManager.'):
    cover = cover.replace(prefix,'')
# Only successful library launches can set a nonzero handoff deadline.
assert activity.count('gameHandoff=SystemClock.elapsedRealtime()') == 1
launch = activity[activity.index('case "launchPeanut":'):activity.index('private final Runnable handoffTimeout')]
assert 'companionFor(paired,docked,dual,titleLink,system,id,uri)' in launch
assert launch.index('if(!error.isEmpty())') < launch.index('if(companion){' ) < launch.index('hardware.stageCompanion(') < launch.index('companionPending=companion;') < launch.index('gameHandoff=SystemClock.elapsedRealtime()')
assert 'getApplicationIcon(id)' in cover
assert 'put("id",pkg).put("uri",pkg)' in (src/'Emulators.java').read_text()

model = """
class NameNotFoundException extends Exception {}
class Canvas {
    Bitmap target;
    Canvas(Bitmap b){target=b;}
}
class Bitmap {
    boolean painted;
    enum Config {ARGB_8888}
    static Bitmap createBitmap(int w,int h,Config config) {
        assert w==256 && h==256 && config==Config.ARGB_8888;
        return new Bitmap();
    }
}
class Drawable {
    void setBounds(int l,int t,int r,int b) {assert l==18 && t==18 && r==238 && b==238;}
    void draw(Canvas c) {c.target.painted=true;}
}
class Cases {
    int lookups;
    Cases storage=this;
    Cases getPackageManager(){return this;}
    Bitmap saved=new Bitmap();
    Bitmap art(String id){return "custom".equals(id)?saved:null;}
    Drawable getApplicationIcon(String id) throws NameNotFoundException {
        lookups++;
        if ("missing".equals(id)) throw new NameNotFoundException();
        if ("denied".equals(id)) throw new SecurityException();
        return new Drawable();
    }
""" + policy + cover + """
    public static void main(String[] args) {
        Cases c=new Cases();
        assert c.loadImage("custom")==c.saved;
        assert c.loadImage("rom-1")==null && c.loadImage("")==null && c.lookups==0;
        assert c.loadImage("test.android").painted;
        assert c.loadImage("missing")==null && c.loadImage("denied")==null;
        for (int mask=0;mask<8;mask++) {
            boolean paired=(mask&1)!=0, docked=(mask&2)!=0, dual=(mask&4)!=0;
            boolean allowed=paired && !docked && !dual;
            for(String system:new String[]{"Android","Arcade","Dreamcast","Custom","3DS"})
                assert companionFor(paired,docked,dual,false,system,"example","example")==allowed;
            assert companionFor(paired,docked,dual,true,"Peanuts Native","","")==allowed;
            assert !companionFor(paired,docked,dual,false,"Android","","");
            assert !companionFor(paired,docked,dual,false,"Android","one","another");
        }
        System.out.println("PASS installed icon, stored cover, missing package, permissions and paired handoff policy");
    }
}
"""
with tempfile.TemporaryDirectory() as temp:
    source = Path(temp)/'Cases.java'
    source.write_text(model)
    subprocess.run(['javac','--release','17',str(source)],check=True)
    subprocess.run(['java','-ea','-cp',temp,'Cases'],check=True)

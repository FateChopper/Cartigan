"""Run the Android local artwork batch against controlled picker and queue doubles."""
from pathlib import Path
from subprocess import run
from tempfile import TemporaryDirectory

folder=Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
src=(folder/'Services.java').read_text().split('final class LocalArt',1)[1]
def part(first,last):
    start=src.index(first)
    return src[start:src.index(last,start)]

storage=(folder/'Storage.java').read_text()
writer=storage[storage.index('    void saveArt('):storage.index('    void saveAutomatic(')]
java="""
import java.io.IOException;
import java.util.*;
import java.text.Normalizer;
import java.util.regex.Pattern;

class Test {
    record Uri(String display,int serial){}
    record JSONObject(String id,String title) {
        String optString(String field, String fallback) { return field.equals("id")?id:title; }
    }
    class JSONArray {
        int cancel=-1, visited;
        int length(){return 20006;}
        JSONObject optJSONObject(int i) {
            visited++;
            if (cancel == i) generation++;
            return switch(i) {
                case 0 -> new JSONObject("rom-first","Beacon");
                case 20000 -> new JSONObject("rom-collision","Beacon (USA)");
                case 20001 -> new JSONObject("rom-after","Final Landing");
                case 20002 -> new JSONObject("rom-dup","Twin");
                case 20003 -> new JSONObject("rom-protected","Protected");
                case 20004 -> new JSONObject("rom-late","Late");
                case 20005 -> new JSONObject("rom-other","Last");
                default -> new JSONObject("rom-"+i,"Other "+i);
            };
        }
    }
    Test host=this, storage=this, dialog=this;
    List<Runnable> pending=new ArrayList<>();
    List<String> saved=new ArrayList<>();
    int generation=1, reads;
    boolean protectLate;
    boolean isFinishing(){return false;}
    boolean isDestroyed(){return false;}
    void runOnUiThread(Runnable fn){pending.add(fn);}
    void dismiss(){}
    void status(String text){}
    void setMessage(String text){}
    boolean hasArt(String id){
        return id.equals("rom-protected") || (protectLate && id.equals("rom-late"));
    }
    interface Job { void run() throws Exception; }
    List<Job> writes=new ArrayList<>();
    int writer, LIMIT=20;
    final class Folder {
        void put(String file,byte[] bytes){saved.add(file+"#"+bytes[0]);}
    }
    Folder presented=new Folder(),current=presented;
    String hash(String id){return id;}
    void emit(String type,String id){}
    void queue(int worker,String reason,Job action){writes.add(action);}
""" + writer + """
    String filename(Uri uri){return key(uri.display);}
    record Bitmap(int id) {void recycle(){}}
    Bitmap read(Uri uri) throws IOException {reads++;return new Bitmap(uri.serial);}
    byte[] encode(Bitmap bitmap){return new byte[]{(byte)bitmap.id};}
""" + part('    private static final Pattern LOCAL_TAGS', '    private String filename(') + part(
    '    private void batch(', '    private Bitmap read(') + part(
    '    private void post(', '    private void dismiss()') + """
    void exercise(int scenario) throws Exception {
        JSONArray roms=new JSONArray();
        if(scenario==1)roms.cancel=19999;
        List<Uri> selected=new ArrayList<>(List.of(
            new Uri("Beacon",1),new Uri("FINAL LANDING",2),new Uri("Twin",3),
            new Uri("Twin",4),new Uri("Protected",5),new Uri("Late",6),new Uri("No game",7)));
        if(scenario==3)Collections.reverse(selected);
        batch(1,presented,roms,new LinkedHashSet<>(selected));
        if(scenario==1){
            assert roms.visited==20000 && pending.isEmpty() && reads==0;
            return;
        }
        assert roms.visited==20006 && reads==2 && saved.isEmpty();
        if(scenario==2)generation++;
        if(scenario==4)presented=current=new Folder();
        pending.forEach(Runnable::run);
        if(scenario==5)presented=current=new Folder();
        protectLate=true; // A player cover arrives between the UI and writer queues.
        for(Job job:writes)job.run();
        assert saved.equals(scenario==2 || scenario>=4 ? List.of() : List.of("art-rom-after.bin#2")) : saved;
        saveArt("rom-late",new byte[]{9});
        writes.get(writes.size()-1).run();
        assert saved.contains("art-rom-late.bin#9");
    }
    void editions(boolean reverse) throws Exception {
        String[] titles = {"Game+", "Safe", "Orbit+ (USA)", "Arabia++", "कला", "Orbit", "Retro + Plus"};
        JSONArray games = new JSONArray() {
            int length(){ return titles.length; }
            JSONObject optJSONObject(int i) { return new JSONObject("rom-"+i,titles[i]); }
        };
        List<Uri> images = new ArrayList<>(List.of(
                new Uri("Game",1), new Uri("Safe+",2), new Uri("ORBIT ＋",3), new Uri("Arabia+",4),
                new Uri("कल",5), new Uri("Orbit",6), new Uri("retro+plus",7)));
        if (reverse) Collections.reverse(images);
        batch(1, presented, games, new LinkedHashSet<>(images));
        pending.forEach(Runnable::run);
        for (Job job : writes) job.run();
        Collections.sort(saved);
        assert reads == 3;
        assert saved.equals(List.of("art-rom-2.bin#3","art-rom-5.bin#6","art-rom-6.bin#7")) : saved;
        assert key("+++").isEmpty() && key("Z".repeat(513)).isEmpty();
    }
    public static void main(String[] args) throws Exception {
        new Test().editions(false);
        new Test().editions(true);
        System.out.println("PASS local batch keeps plus editions and combining marks separate in both picker orders");
        for(int scenario=0;scenario<6;scenario++)new Test().exercise(scenario);
        System.out.println("PASS local cover batch rejects collision at #20001, imports #20002, preserves edits and cancellation");
    }
}
"""
with TemporaryDirectory() as tmp:
    test=Path(tmp)/'Test.java'
    test.write_text(java)
    run(['javac','--release','17',test],check=True)
    run(['java','-ea','-cp',tmp,'Test'],check=True)

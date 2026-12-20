"""Run the shipped bridge handlers with a Java stage and two queued executors."""
from pathlib import Path
from subprocess import run
from tempfile import TemporaryDirectory


activity = Path(__file__).resolve().parents[1] / 'app/src/main/java/dev/thor/home/MainActivity.java'
source = activity.read_text()


def section(first, after):
    start = source.index(first)
    return source[start:source.index(after, start)]


java = r'''
import java.util.*;
import java.util.concurrent.Executor;

class Delivery {
    record JSONObject(String id, int battery, boolean preview) {
        boolean has(String key){return preview && key.equals("folder");}
        String optString(String key){return key.equals("system")?"GBA":id;}
        static String quote(String value){return value;}
    }
    record Bitmap(String id, boolean isRecycled) {}
    Queue<Runnable> work=new ArrayDeque<>(), ui=new ArrayDeque<>();
    Executor worker=work::add;
    void runOnUiThread(Runnable task){ui.add(task);}
    Map<String,Bitmap> images=new HashMap<>();
    List<String> covers=new ArrayList<>(), scripts=new ArrayList<>(), cards=new ArrayList<>();
    Bitmap cover(String id){covers.add(id);return new Bitmap(id,false);}
    Delivery stage=this,hardware=this,lights=this;
    void evaluateJavascript(String js,Object callback){scripts.add(js);}
    void card(String title,String system,Bitmap art){
        assert system.equals("GBA") && (art==null || title.equals(art.id())&&!art.isRecycled());
        cards.add(title+(art==null?" empty":" art"));
    }
    int sequence,openChecks,refreshes;
    boolean running=true,paired=true,stageReady=true,dispatching;
    void refresh(){refreshes++;}
    void finishOpening(){openChecks++;}
''' + section('private String scene;', 'private static final long HANDOFF_MS') + section(
    'private void showScene()', 'private void emit('
) + section('private void card(', 'private boolean acceptsSession(') + '''
    void send(String command,JSONObject p){
        switch(command){
''' + section('case "scene":', 'case "lights":') + '''
        }
    }
    final JSONObject a=new JSONObject("A",35,true),b=new JSONObject("B",35,true);
    void delivery(){
        send("scene",a);
        send("card",new JSONObject("A",35,true));
        assert scripts.size()==1 && openChecks==2 && refreshes==1 : scripts;
        work.remove().run(); // The old decode finished, but its UI callback is late.
        send("scene",b);
        send("card",b);
        ui.remove().run();
        assert cards.isEmpty();
        work.remove().run();
        ui.remove().run();
        assert cards.equals(List.of("B art")) && scripts.size()==2;
        JSONObject changed=new JSONObject("B",36,true);
        send("card",changed);
        assert scripts.size()==3 && scripts.get(2).contains(changed.toString());
        images.put("B",new Bitmap("B",false));
        send("card",new JSONObject("B",0,false));
        work.remove().run(); // Superseded before decode by the cached launch card.
        assert covers.equals(List.of("A","B")) && ui.isEmpty() && work.isEmpty();
        assert cards.equals(List.of("B art","B art"));
        send("card",new JSONObject("C",0,false));
        assert cards.get(2).equals("C empty") && scripts.size()==3;
        work.remove().run();
        ui.remove().run();
        assert cards.get(3).equals("C art") && refreshes==5;
    }
    void lifecycle(){
        stageReady=false;
        send("scene",a);
        send("card",b);
        assert scripts.isEmpty();
        stageReady=true;showScene();
        assert scripts.size()==1 && scripts.get(0).contains(b.toString());
        running=false;send("card",b);assert scripts.size()==1;
        running=true;showScene(); // Resuming always replays the retained scene.
        paired=false;send("scene",b);assert scripts.size()==2;
        paired=true;showScene(); // A new pairing also needs the same scene.
        assert scripts.size()==3 && new HashSet<>(scripts).size()==1;
        dispatching=true;
        send("scene",a);send("card",a);
        assert scripts.size()==3;
        dispatching=false;send("card",a);
        assert scripts.size()==4 && scripts.get(3).contains(a.toString());
        scene=null; // Profile replacement discards the previous state.
        send("card",a);
        assert scripts.size()==5;
    }
    public static void main(String[] args){
        new Delivery().delivery();
        new Delivery().lifecycle();
        System.out.println("PASS one stage delivery, changed snapshot, latest cover, launch, readiness, resume and pairing");
    }
}
'''
with TemporaryDirectory() as folder:
    fixture = Path(folder) / 'Delivery.java'
    fixture.write_text(java)
    run(['java', '-ea', str(fixture)], check=True)

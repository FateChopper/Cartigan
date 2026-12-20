"""Exercise production native catalogue, picker and title-only handoff with JDK doubles."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess

src=Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
s=(src/'RescueLibrary.java').read_text()
def part(start,stop):
    begin=s.index(start)
    return s[begin:s.index(stop,begin)]
assert 'addPeanutLinks(settings, library, systems)' in s
assert 'skipped = skippedFiles;' in s
for method in ('choose','choosePlayer'):
    key='    private void '+method+'(Game game) {'
    if method=='choosePlayer' and key not in s:continue
    assert s.split(key,1)[1].strip().startswith('if (game.link != null) { choosePeanut(game); return; }')
linkMethods=part('    private boolean currentLink(', '    private final class Rows extends BaseAdapter')
assert '.launch(' not in linkMethods and '.grant' not in linkMethods and '.uri' not in linkMethods
java=r"""
import java.util.*;
class Links {
    static class JSONObject extends LinkedHashMap<String,Object>{
        JSONObject add(String key,Object value){put(key,value);return this;}
        Object opt(String key){return get(key);}
        JSONObject optJSONObject(String key){return get(key) instanceof JSONObject value ? value : null;}
        String optString(String key){return String.valueOf(getOrDefault(key,""));}
        boolean optBoolean(String key,boolean fallback){return get(key) instanceof Boolean value ? value : fallback;}
        Iterator<String> keys(){return keySet().iterator();}
    }
    static final class Game {
        final String id, uri, path, filename, system, title, terms, pkg, core, link;
        final boolean art, favorite;
        final int recent;
""" + part('        Game(String titleId,', '        boolean valid(Storage storage)') + """
    }
""" + part('    private static JSONObject child(', '    private static final class Game') + part('    private static void addPeanutLinks(', '    private void cycle(') + """
    static final String A="dev.nxnative.android", B=A+".peanuts", ID="0100ABCDEF123456";
    boolean ready=true,visible=true,closed,opening,throwing,failed;
    String profileTree="selected",profile=profileTree,display="",target="";
    Links owner=this, storage=this, prefs=this, status=this, navigator=this, worker=this;
    Object folder=this, confirmation;
    int revision, launches;
    Runnable pending;
    Set<Integer> pressed = new HashSet<>();
    ConsoleDialog question;
    List<Game> shown=new ArrayList<>();
    List<String> available=new ArrayList<>(List.of(A,B));
    boolean isShowing(){return visible;}
    boolean isFinishing(){return false;}
    boolean isDestroyed(){return false;}
    void reset(){}
    void execute(Runnable r){r.run();}
    void runOnUiThread(Runnable r){pending=r;}
    Object getContext(){return this;}
    Object profileIdentity(){return this;}
    String getString(String key,String fallback){return profile;}
    void updateStatus(){}
    void dismiss(){closed=true;}
    void setText(String s){display=s;}
    class Emulators {
        Emulators(Links o){}
        List<String> choices(String system,boolean manual){
            assert system.equals("Peanuts Native") && !manual;
            if(throwing)throw new SecurityException();
            return available;
        }
        String launchPeanut(String pkg,String id){
            assert available.contains(pkg) && ID.equals(id);
            target=pkg;
            launches++;
            return failed?"Missing build":"";
        }
    }
    static class ShelfRocker {static void prepareChild(Object host,Object parent,Object dialog){}}
    interface Listener {void click(ConsoleDialog d,int which);}
    static class ConsoleDialog {
        String[] labels;
        boolean visible,cancelFocused;
        String msg;
        Listener listener;
        boolean isShowing(){return visible;}
        void show(){visible=true;}
        void focusCancel(){cancelFocused=true;}
        void select(int i){visible=false;listener.click(this,i);}
        static class Builder{
            ConsoleDialog d=new ConsoleDialog();
            Builder(Object c){}
            Builder setTitle(String title){return this;}
            Builder setMessage(String s){d.msg=s;return this;}
            Builder setNegativeButton(String label,Object handler){return this;}
            Builder setItems(String[] labels,Listener l){d.labels=labels; d.listener=l;return this;}
            ConsoleDialog create(){return d;}
        }
    }
""" + linkMethods + r"""
    Game load(String saved){
        JSONObject links=new JSONObject()
            .add(ID.toLowerCase(Locale.ROOT),new JSONObject().add("name","  Étoile du soir  ").add("pkg",saved))
            .add(ID,new JSONObject().add("name","duplicate"))
            .add("0100ABCDEF12345Z",new JSONObject().add("name","invalid id"))
            .add("1100ABCDEF123456",new JSONObject().add("name","break\nline"))
            .add("2100ABCDEF123456",new JSONObject().add("name",42))
            .add("3100ABCDEF123456",null)
            .add("3100ABCDﬀ123456",new JSONObject().add("name","non-ASCII digits"))
            .add("4100ABCDEF123456",new JSONObject().add("name","x".repeat(81)));
        JSONObject settings=new JSONObject().add("peanutLinks",links).add("peanutHome",false)
            .add("players",new JSONObject().add("Peanuts Native",new JSONObject().add("pkg",B)));
        Set<String> tabs=new HashSet<>();
        addPeanutLinks(settings,shown,tabs);
        assert tabs.isEmpty() && shown.isEmpty();
        settings.remove("peanutHome");
        addPeanutLinks(settings,shown,tabs);
        assert tabs.equals(Set.of("Peanuts links")) && shown.size()==1;
        Game game=shown.get(0);
        assert ID.equals(game.link) && game.id.equals("peanut-"+ID) && game.uri.isEmpty();
        assert game.title.equals("Étoile du soir") && new PocketQuery("etoile abcdef Peanuts").matches(game.terms);
        assert !game.favorite && !game.art && game.recent<0;
        return game;
    }
    void stale(int scenario,boolean beforePicker){
        Game g=load(B);
        choosePeanut(g);
        Runnable query=pending;
        choosePeanut(g);
        assert query==pending && opening && question==null;
        if(!beforePicker)query.run();
        switch(scenario){
            case 0:visible=false;break;
            case 1:closed=true;break;
            case 2:ready=false;break;
            case 3:profile="elsewhere";break;
            case 4:folder=null;break;
            case 5:folder=new Object();break;
            case 6:revision++;break;
            case 7:shown.clear();break;
        }
        if(beforePicker){query.run();assert question==null;}
        else question.select(0);
        assert !opening && launches==0;
    }
    void launch(String saved, int choice, String expected,boolean fail){
        Game g=load(saved);
        choosePeanut(g);pending.run();
        assert !opening && question.cancelFocused && question.labels.length==2;
        assert !question.msg.contains("evil") && !Arrays.toString(question.labels).contains("evil");
        assert question.msg.contains(g.title) && question.msg.contains(ID);
        ConsoleDialog pick=question;
        failed=fail;
        pick.select(choice);
        pick.select(choice);
        assert target.equals(expected) && launches==1 && closed!=fail;
        if(fail)assert display.equals("Missing build");
    }
    void missing(boolean denied){
        throwing=denied;
        if(!denied)available.clear();
        choosePeanut(load(A));pending.run();
        assert question.labels.length==0 && question.msg.contains("No compatible");
        question.select(0);assert launches==0;
    }
    public static void main(String[] args){
        for(int i=0;i<8;i++){
            new Links().stale(i,true);
            new Links().stale(i,false);
        }
        new Links().launch("",0,B,false);
        new Links().launch(B,1,A,false);
        new Links().launch(A,0,A,true);
        new Links().launch("evil.pkg/.X",0,A,false);
        new Links().missing(false);
        new Links().missing(true);
    }
}
""" + (src/'PocketQuery.java').read_text().split('package dev.thor.home;')[1]
with TemporaryDirectory() as folder:
    file=Path(folder)/'Links.java'
    file.write_text(java)
    subprocess.run(['java','-ea',file],check=True)
print('PASS native Peanuts links, hidden links, title search, explicit builds, failed launch and 16 stale pickers')

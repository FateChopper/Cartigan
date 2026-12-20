"""Execute the real cold-start and rescue handlers with an isolated in-memory provider."""
from pathlib import Path
import subprocess
import tempfile

project = Path(__file__).resolve().parents[1]
s=(project/'app/src/main/java/dev/thor/home/Storage.java').read_text()
load=s[s.index('    void load()'):s.index('    private void publishRoms(')]
logic=s[s.index('        boolean copyArtwork('):s.rindex('\n    }\n}')]
start=logic.index('        private boolean validPayload(')
logic=logic[:start]+'''
    boolean validPayload(String k,String v) {return v.startsWith("[") || v.startsWith("{");}
'''+logic[logic.index('        String read(',start):]
hashfn=s[s.index('    private static String hash('):s.index('    void saveArt(')]
rescue=(project/'app/src/main/java/dev/thor/home/RescueLibrary.java').read_text()
receiver=rescue[rescue.index('    private void receive('):rescue.index('        if (!"roms".equals(key)) return;')]
java="""
import java.util.*;
import java.io.*;
import java.nio.charset.StandardCharsets;

class Lifecycle {
  record Uri(String id) { static Uri parse(String value){return new Uri(value);} public String toString(){return id;} }
  static class Context{static final int MODE_PRIVATE=0;}
  static class JSONObject {
      String data;
      JSONObject(String s){data=s;}
      String getString(String k){return "id";}
      String optString(String key){return data.contains("game-B") ? "root-B/demo" : "root-A/demo";}
  }
  static class JSONArray { String data="[]"; JSONArray(){} JSONArray(String s){data=s;} int length(){return data.equals("[]")?0:1;} JSONObject getJSONObject(int i){return new JSONObject(data);} }
  static class Prefs extends HashMap<String,String> {
      boolean fail;
      Prefs edit(){return this;}
      Prefs putString(String k,String v){if(v==null)remove(k);else put(k,v);return this;}
      void apply(){}
      Prefs remove(String k){super.remove(k);return this;}
      String getString(String k,String v){return getOrDefault(k,v);}
      boolean commit(){boolean previous=fail;fail=false;return !previous;}
  }

  Lifecycle activity=this;
  Object writer=this;
  Prefs prefs=new Prefs();
  Prefs getSharedPreferences(String name,int mode){return prefs;}
  void runOnUiThread(Runnable callback){callback.run();}
  boolean closed;
  Uri romTree;
  boolean allows(Uri root,String game){return game.startsWith(root.toString()+"/");}
  boolean cardMissing, revoked, denied;
  record UriPermission(Uri getUri,boolean isReadPermission){}
  Lifecycle resolver=this;
  List<UriPermission> getPersistedUriPermissions(){
    if(denied)throw new SecurityException();
    return List.of(new UriPermission(new Uri("root-A"),true),new UriPermission(new Uri("root-B"),!revoked));
  }
  int pickers;
  Uri scanRoot;
  void pickRoms(){pickers++;}
  void startScan(Uri root){scanRoot=root;}
""" + s[s.index('    boolean sameRoot()'):s.index('    Storage(Activity')] + s[s.index('    void scan()'):s.index('    private void cancelScan()')] + """
  Folder current, presented;
  List<String> events=new ArrayList<>();
  void emit(String type,String value){events.add(type+"="+value);}
  void publishInfo(){}
  void publishRoms(JSONArray games){emit("roms",games.data);}
  void cancelScan(){}
  interface Job{void run()throws Exception;}
  void queue(Object ignored,String name,Job job){try{job.run();}catch(Exception e){emit("status",name+" failed. "+e);}}
  Map<String,byte[]> slots=new HashMap<>();
  class Folder{
      Uri directory;
      File local;
      String rootKey;
      Folder(Uri source,boolean create) throws IOException {
          if(cardMissing && source!=null)throw new IOException();
          directory=source;
          rootKey=profileRootKey(source==null?null:source.toString());
          local=source==null?new File("local"):null;
      }
      boolean pendingSlot(String name){return false;}
      boolean has(String name){return slots.containsKey(name);}
      byte[] get(String name) throws IOException {return slots.get(name);}
      void put(String name,byte[] data){slots.put(name,data);}
""" +logic+"    }\n"+hashfn+load+r"""
  void test(boolean badProfile,boolean badIndex)throws Exception{
    String profile="{\"name\":\"saved\"}", index="[{\"id\":\"game\"}]";
    for(String key:List.of("profile","index")){
      if(key.equals("profile")?badProfile:badIndex) {
        slots.put(key+"0.bin",new byte[8]);
        slots.put(key+"1.bin",new byte[0]);
      } else new Folder(null,false).write(key,key.equals("profile")?profile:index);
    }
    prefs.put("roms","root-A");
    Map<String,byte[]> before=new HashMap<>(slots);
    load();
    assert current!=null && current==presented;
    assert events.get(0).equals("profile="+(badProfile?"{}":profile));
    assert events.get(1).equals("roms="+(badIndex?"[]":index));
    assert events.get(2).equals("storageWarning=")==(!badProfile&&!badIndex);
    assert current.blocked.contains("profile")==badProfile;
    assert current.blocked.contains("index")==badIndex;
    for(String key:current.blocked){
        try{current.write(key,"{}");throw new AssertionError("Modified damaged "+key);}
        catch(IOException expected){}
    }
    assert before.equals(slots);
    if(badProfile||badIndex) {
        try{publish(new Folder(new Uri("external"),false),new Uri("external"),false);throw new AssertionError();}
        catch(IOException expected){}
        assert current.local!=null && current==presented;
    }
  }
  void seed(String game)throws Exception{
    slots.clear();
    Folder folder=new Folder(null,false);
    folder.write("profile","{}");
    folder.write("index","["+game+"]");
  }
  void shelfReads()throws Exception{
    String a=profileRootKey("A");
    prefs.put("profile","A");
    prefs.put("roms","root-A");
    seed("game-A");
    Map<String,String> previous=new HashMap<>(prefs);
    Map<String,byte[]> originals=new HashMap<>(slots);
    loadShelf();
    assert sameRoot() && prefs.equals(previous) && slots.equals(originals);
    prefs.put("roms","root-B");assert !sameRoot();
    prefs.put("roms","root-A");assert sameRoot();
    prefs.put("profile","B");assert !sameRoot();
    prefs.put("profile","A");assert sameRoot();
    prefs.put(a,"root-A");prefs.remove("roms");assert sameRoot();
    prefs.put(a,"root-B");assert !sameRoot();
    prefs.clear();prefs.put("profile","B");prefs.put("roms","root-A");
    cardMissing=true;
    loadShelf();
    assert current.local!=null && !sameRoot() && prefs.size()==2;
    System.out.println("Passed read-only shelf, legacy grant, parallel migration, root replacement and SD fallback");
  }
  void profileTrees()throws Exception{
    String a=profileRootKey("A"), b=profileRootKey("B"), local=profileRootKey(null);
    prefs.put("profile","A");
    prefs.put("roms","root-A");
    seed("game-A");
    load();
    assert sameRoot() && "root-A".equals(prefs.get(a)) && !prefs.containsKey("roms");
    seed("game-B");
    publish(new Folder(new Uri("B"),false),new Uri("B"),false);
    assert romTree==null && !sameRoot() && events.get(events.size()-1).contains("ROM folder");
    prefs.put(b,"root-B");
    load();
    assert "root-B".equals(romTree.toString()) && sameRoot();
    revoked=true;
    assert !sameRoot();
    scan();
    assert pickers==1 && scanRoot==null;
    load();
    assert romTree==null && "root-B".equals(prefs.get(b));
    assert events.get(events.size()-1).contains("ROM folder");
    revoked=false;
    load();
    assert sameRoot();
    denied=true;
    assert !sameRoot();
    denied=false;
    scan();
    assert pickers==1 && romTree.equals(scanRoot);
    seed("game-A");
    publish(new Folder(new Uri("A"),false),new Uri("A"),false);
    assert "root-A".equals(romTree.toString()) && sameRoot();
    // Existing choice survives a failed copy but never migrates into a new profile.
    prefs.put(b+"-previous","old-B");
    prefs.put(profileRootKey("clone")+"-previous","old-clone");
    // Copy into a new profile only when the index was copied too.
    prefs.fail=true;
    try {publish(new Folder(new Uri("B"),false),new Uri("B"),true);throw new AssertionError();}
    catch(IOException expected){}
    assert "A".equals(prefs.get("profile")) && "root-B".equals(prefs.get(b)) && sameRoot();
    assert "old-B".equals(prefs.get(b+"-previous"));
    publish(new Folder(new Uri("clone"),false),new Uri("clone"),true);
    assert !prefs.containsKey(profileRootKey("clone")+"-previous");
    assert "root-A".equals(prefs.get(profileRootKey("clone"))) && sameRoot();
    // A changed pointer invalidates an outstanding rescue handoff.
    prefs.put(profileRootKey("clone"),"root-B");
    assert !sameRoot();
    load();
    assert romTree==null && !sameRoot();
    // A legacy SD pointer may never become the temporary local profile root.
    prefs.clear();
    prefs.put("profile","B");
    prefs.put("roms","root-B");
    cardMissing=true;
    load();
    assert current.local!=null && romTree==null && !prefs.containsKey(local);
    prefs.put(local,"root-A");
    load();
    assert current.local!=null && "root-A".equals(romTree.toString()) && sameRoot();
    cardMissing=false;
    seed("game-B");
    load();
    assert "root-B".equals(romTree.toString()) && "root-A".equals(prefs.get(local));
    prefs.put("roms","stale");
    load();
    assert "root-B".equals(romTree.toString()) && !prefs.containsKey("roms");
    prefs.clear();
    prefs.put("roms","root-B");
    load();
    assert current.local!=null && "root-B".equals(prefs.get(local)) && sameRoot();
    // Never accept an ambiguous global pointer without matching game entries.
    for(boolean empty:new boolean[]{true,false}){
      prefs.clear();
      prefs.put("roms","root-A");
      if(empty)slots.clear();else seed("game-B");
      load();
      assert romTree==null && !prefs.containsKey(local) && !prefs.containsKey("roms");
    }
    System.out.println("Passed profile switch, revoked access, re-selection, pointer rollback, clone, stale root, local fallback and legacy migration.");
  }
  void returnToDevice()throws Exception{
    String sd=profileRootKey("B"),local=profileRootKey(null);
    prefs.put("profile","B");prefs.put(sd,"root-B");prefs.put(local,"root-A");
    seed("game-B");load();
    Folder active=current;
    assert sameRoot() && active.local==null;
    // Fixture now represents the device snapshots. All reads must leave them intact.
    seed("game-A");
    Map<String,byte[]> before=new HashMap<>(slots);
    events.clear();
    prefs.fail=true;useLocalProfile();
    assert current==active && presented==active && sameRoot();
    assert "B".equals(prefs.get("profile")) && "root-B".equals(prefs.get(sd));
    assert "root-A".equals(prefs.get(local)) && before.equals(slots);
    presented=new Folder(new Uri("A"),false);
    useLocalProfile();assert current==active && prefs.containsKey("profile");
    presented=active;
    prefs.put("profile","other");useLocalProfile();
    assert current==active && "other".equals(prefs.get("profile"));
    prefs.put("profile","B");
    slots.put("index1.bin",new byte[0]);useLocalProfile();
    assert current==active && prefs.containsKey("profile");
    slots.clear();slots.putAll(before);events.clear();
    useLocalProfile();
    assert current!=active && current==presented && current.local!=null;
    assert "root-A".equals(romTree.toString()) && sameRoot();
    assert !prefs.containsKey("profile") && "root-B".equals(prefs.get(sd));
    assert before.equals(slots) && events.contains("roms=[game-A]");
    active=current;useLocalProfile();assert current==active;
    load();assert current.local!=null && sameRoot();
    System.out.println("PASS device return, stale identity, blocked snapshots, pointer rollback and restart");
  }
  void chooseFallback()throws Exception{
    String sd=profileRootKey("B");
    prefs.put("profile","B");prefs.put("roms","root-B");cardMissing=true;
    seed("game-A");load();
    Folder active=current;
    assert active.local!=null && romTree==null && "B".equals(prefs.get("profile"));
    prefs.fail=true;useLocalProfile();
    assert current==active && "B".equals(prefs.get("profile"));
    assert "root-B".equals(prefs.get("roms")) && !prefs.containsKey(sd);
    useLocalProfile();
    assert current!=active && current.local!=null && romTree==null;
    assert !prefs.containsKey("profile") && !prefs.containsKey("roms");
    assert "root-B".equals(prefs.get(sd)) && !prefs.containsKey(profileRootKey(null));
    cardMissing=false;load();
    assert current.local!=null && romTree==null;
    System.out.println("PASS temporary device fallback, legacy SD root preservation, fail and retry");
  }
  void pointer()throws Exception{
    prefs.put("profile","old-tree");
    current=presented=new Folder(new Uri("old-tree"),false);
    prefs.fail=true;
    try {publish(new Folder(new Uri("new-tree"),false),new Uri("new-tree"),false);throw new AssertionError();}
    catch(IOException expected){}
    assert "old-tree".equals(prefs.get("profile")) && "old-tree".equals(current.directory.toString());
    assert current==presented && events.isEmpty();
    Folder f=new Folder(null,false);
    byte[] original=new byte[]{1,2,3};
    assert f.copyArtwork("art.bin",original);
    assert f.copyArtwork("art.bin",original.clone());
    assert !f.copyArtwork("art.bin",new byte[]{1});
    assert slots.get("art.bin")==original;
  }

  boolean ready, failed;
  String profile, note="";
  Object folder;
  void updateStatus(){}
  void fail(String value){failed=true;}
""" + receiver + """
  }
  void rescue(){
    folder=new Object();
    receive("status","Recovered the last valid backup.");
    assert !failed && !note.isEmpty();
    ready=true;
    receive("storageWarning","ROM index read-only");
    receive("status","SD profile unavailable.");
    assert !failed && note.startsWith("ROM index");
    folder=null;
    receive("status","Profile load failed.");
    assert failed;
  }
  public static void main(String[] args)throws Exception{
    for(int mode=0;mode<4;mode++)new Lifecycle().test((mode&1)!=0,(mode&2)!=0);
    new Lifecycle().shelfReads();
    new Lifecycle().profileTrees();
    new Lifecycle().pointer();
    new Lifecycle().returnToDevice();
    new Lifecycle().chooseFallback();
    new Lifecycle().rescue();
    System.out.println("Passed all four startup combinations, blocked writes, strict SD opening, pointer rollback, artwork conflict and rescue notes.");
  }
}
"""
with tempfile.TemporaryDirectory() as scratch:
    test=Path(scratch)/'Lifecycle.java'
    test.write_text(java)
    subprocess.run(['java','-ea','--source','17',test],check=True)

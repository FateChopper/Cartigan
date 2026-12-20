"""Fault-inject the production SD copy path before adoption, without touching a volume."""
from pathlib import Path
import subprocess
import tempfile
import sys
root=Path(sys.argv[1] if len(sys.argv)>1 else Path(__file__).resolve().parents[1])
s=(root/'app/src/main/java/dev/thor/home/Storage.java').read_text()
if '    private static boolean artworkFile(' in s:
    picker=s[s.index('    private static boolean artworkFile('):s.index('    void load() {')]
else:
    # Baseline control from the original inline picker branch.
    start=s.index('                // A scan started for the previous profile')
    picker='void selectProfile(Uri tree)throws Exception {\n'+s[start:s.index('            }\n        });\n        return true;',start)]+'\n}'
logic=s[s.index('        boolean copyArtwork('):s.rindex('\n    }\n}')]
start=logic.index('        private boolean validPayload(')
logic=logic[:start]+'''
    boolean validPayload(String key,String value){
        return value.startsWith(key.equals("profile")?"{":"[");
    }
'''+logic[logic.index('        String read(',start):]
hashfn=s[s.index('    private static String hash('):s.index('    private static String profileRootKey(')]
java="""
import java.util.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
class Transfer {
    static final String NAME="ThorHomeV2", ART="art-"+"1".repeat(36)+".bin",
        OTHER="auto-"+"2".repeat(36)+".bin";
    record Uri(String id){}
    static final Uri CARD=new Uri("new");
    static class Media {
        Map<String,byte[]> files=new LinkedHashMap<>();
        String pending, offline, truncate;
        List<String> writes=new ArrayList<>();
    }
    Media source=new Media(), destination=new Media();
    class Folder {
        final Media store;
        Folder(Uri root,boolean create) {store=root==null?source:destination;}
        boolean pendingSlot(String name){return name.equals(store.pending);}
        Collection<String> names(){return store.files.keySet();}
        boolean has(String name){return store.files.containsKey(name);}
        byte[] get(String name)throws IOException {
            if(name.equals(store.offline))throw new IOException("Disconnected");
            return store.files.get(name);
        }
        void put(String name,byte[] data)throws IOException{
            store.writes.add(name);
            store.files.put(name,name.equals(store.truncate)?Arrays.copyOf(data,1):data.clone());
        }
        void confirmSelection(Uri root)throws IOException {
            if(lost)throw new IOException("Card gone");
            confirmed=true;
        }
"""+logic+"""
    }
    Folder current=new Folder(null,false), original=current;
    Folder dest=new Folder(CARD,true);
    boolean confirmed, adopted, copied, lost;
    void cancelScan(){}
    void emit(String type,String value){}
    void publish(Folder folder,Uri tree,boolean clone)throws IOException{
        assert confirmed && folder.get("profile1.bin")!=null;
        current=folder;
        adopted=true;
        copied=clone;
    }
"""+hashfn+picker+"""
    Transfer(boolean games)throws Exception{
        original.write("profile","{Alice}");
        if(games) original.write("index","[First]");
        source.files.put(ART,new byte[]{3});
        source.files.put(OTHER,new byte[]{7});
    }
    void refuse(String label)throws Exception{
        var prior=new LinkedHashMap<>(destination.files);
        destination.writes.clear();
        try {selectProfile(CARD);}catch(IOException expected){}
        assert current==original && !adopted && destination.writes.isEmpty() &&
                prior.equals(destination.files) : label+" wrote "+destination.writes+" adopted "+adopted;
        System.out.println("PASS "+label);
    }
    public static void main(String[] args)throws Exception{
        Transfer t=new Transfer(true);
        t.dest.write("index","[Other]");
        t.refuse("different index");
        t=new Transfer(false);
        t.dest.write("index","[Other]");
        t.refuse("empty source cannot inherit old index");
        t=new Transfer(true);
        t.destination.files.put(OTHER,new byte[]{99});
        t.refuse("late artwork conflict");
        t=new Transfer(true);
        t.destination.files.put("art-"+"9".repeat(36)+".bin",new byte[]{0});
        t.refuse("unrelated cover");
        t=new Transfer(true);
        t.destination.pending="index1.bin";
        t.refuse("pending index");
        t=new Transfer(true);
        t.dest.write("index","[First]");
        t.destination.files.put("index0.bin",new byte[]{1});
        t.refuse("damaged alternate snapshot");
        t=new Transfer(true);
        t.original.write("profile","{Newer}");
        t.source.offline="profile0.bin";
        t.refuse("newest source offline");
        t=new Transfer(true);
        t.original.write("index","[Newer]");
        t.source.offline="index0.bin";
        t.refuse("newest source index offline");
        t=new Transfer(true);
        t.destination.files.put(ART,new byte[]{3});
        t.dest.write("index","[First]");
        t.destination.writes.clear();
        t.selectProfile(CARD);
        assert t.adopted && t.copied && t.destination.writes.equals(List.of(OTHER,"profile1.bin"));
        assert t.current.read("profile").equals("{Alice}") && t.current.read("index").equals("[First]");
        System.out.println("PASS exact partial copy resumes without rewriting index or art");
        t=new Transfer(true);
        t.source.offline=OTHER;
        try{t.selectProfile(CARD);throw new AssertionError();}catch(IOException expected){}
        assert !t.adopted && t.current==t.original && t.destination.writes.equals(List.of(ART));
        t.source.offline=null;
        t.selectProfile(CARD);
        assert t.adopted && t.destination.writes.equals(List.of(ART,OTHER,"index1.bin","profile1.bin"));
        System.out.println("PASS disconnect after first cover, retry, profile written last");
        t=new Transfer(true);
        t.destination.truncate="index1.bin";
        try{t.selectProfile(CARD);throw new AssertionError();}catch(IOException expected){}
        assert !t.adopted && !t.dest.has("profile1.bin");
        t.refuse("partial index never promoted");
        t=new Transfer(true);
        t.lost=true;
        try{t.selectProfile(CARD);throw new AssertionError();}catch(IOException expected){}
        assert !t.adopted && t.current==t.original;
        t.destination.writes.clear();
        t.lost=false;
        t.selectProfile(CARD);
        assert t.adopted && !t.copied && t.destination.writes.isEmpty();
        System.out.println("PASS destination disappears before commit, reopens without merging");
        t=new Transfer(false);
        t.selectProfile(CARD);
        assert t.adopted && !t.copied && !t.dest.has("index1.bin");
        System.out.println("PASS fresh profile with no game index");
    }
}
"""
with tempfile.TemporaryDirectory() as work:
    Path(work,"Transfer.java").write_text(java)
    subprocess.run(["javac","--release","17","Transfer.java"],check=True,cwd=work)
    subprocess.run(["java","-ea","Transfer"],check=True,cwd=work)


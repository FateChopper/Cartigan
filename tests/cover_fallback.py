"""Use the production artwork source priority against simulated readable and broken documents."""
from pathlib import Path
import subprocess,tempfile
java=Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
code=(java/'Storage.java').read_text()
methods=code[code.index('    Bitmap art(String id) {'):code.index('    private static Bitmap decode(')]
harness="""import java.io.*;
import java.util.*;

class Cases {
    static class Bitmap { int number; Bitmap(int n){number=n;} }
    static class Folder {
        Map<String,byte[]> files=new HashMap<>();
        boolean has(String name){return files.containsKey(name);}
        byte[] get(String name)throws IOException {
            if(files.get(name)==null)throw new IOException();
            return files.get(name);
        }
    }
    static class Uri {String value; static Uri parse(String s){Uri u=new Uri();u.value=s;return u;}}
    static class Covers {static boolean valid(String name){return name.endsWith(".png");}}
    String hash(String id){return id;}
    String getDocumentId(Uri uri){return uri.value;}
    String getType(Uri uri){return mime;}
    boolean allows(String source){return grant;}
    int opened;
    InputStream openInputStream(Uri uri)throws IOException {
        opened++;
        if(next==null)throw new IOException();
        return new ByteArrayInputStream(next);
    }
    byte[] readLimited(InputStream in)throws IOException{return in.readAllBytes();}
    Bitmap decode(byte[] bytes,int size){return bytes==null || bytes.length==0 ? null:new Bitmap(bytes[0]);}
    Folder current=new Folder();
    Map<String,String> adjacent=new HashMap<>();
    Cases resolver=this;
    boolean grant=true;
    String mime="image/png";
    byte[] next;
""" + methods + """
    public static void main(String[] args){
        Cases c=new Cases();
        c.current.files.put("auto-game.bin",new byte[]{3});
        c.adjacent.put("game","opaque");
        c.next=new byte[]{2};
        c.current.files.put("art-game.bin",new byte[]{1});
        assert c.art("game").number==1 && c.opened==0;
        c.current.files.put("art-game.bin",null);
        assert c.art("game").number==2 && c.opened==1;
        c.next=new byte[0];
        assert c.art("game").number==3 && c.opened==2;
        c.next=null;
        assert c.art("game").number==3 && c.opened==3;
        c.next=new byte[]{2};
        c.mime="text/plain";
        assert c.art("game").number==3 && c.opened==3;
        c.adjacent.put("game","file.png");
        c.grant=false;
        assert c.art("game").number==3 && c.opened==3;
        c.current.files.clear();
        assert c.art("game")==null;
        c.grant=true;
        assert c.art("game").number==2 && c.opened==4;
    }
}
"""
with tempfile.TemporaryDirectory() as tmp:
    Path(tmp,'Cases.java').write_text(harness)
    subprocess.run(['javac','--release','17','Cases.java'],check=True,cwd=tmp)
    subprocess.run(['java','-ea','Cases'],check=True,cwd=tmp)
print('PASS manual priority, neighboring file, cache fallback, corrupt file, stale URI, type and grant checks')

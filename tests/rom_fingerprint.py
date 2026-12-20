"""Run the native catalogue reader with instrumented Android data providers."""
from pathlib import Path
from tempfile import TemporaryDirectory
from subprocess import run
base=Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
src=(base/'RomFingerprint.java').read_text()
storage=(base/'Storage.java').read_text()
assert 'current.romFiles = Collections.unmodifiableMap(files)' in storage
assert 'indexedIds = current.romFiles.keySet()' in storage
assert 'owner!=current ? null : owner.romFiles.get(id)' in storage
java="""
import java.io.*;
import java.util.*;
import java.util.function.BooleanSupplier;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
class Probe{
    static """ + src[src.index("final class RomFingerprint"):] + """
    static final String ID="rom-"+UUID.nameUUIDFromBytes("library/Game".getBytes(StandardCharsets.UTF_8));
    static final String URI="content://library/tree/game/document/Game";
    static class Storage{
        String uri=URI;
        boolean root=true,grant=true;
        boolean sameRoot(){return root;}
        boolean allows(String name){return grant && URI.equals(name);}
        String romUri(String id){return uri;}
    }
    record Uri(String name){
        static Uri parse(String s){return new Uri(s);}
        String getAuthority(){return "library";}
    }
    static class DocumentsContract{
        static String getDocumentId(Uri uri){return "Game";}
        static class Document{
            static final String COLUMN_DISPLAY_NAME="name",COLUMN_SIZE="size",COLUMN_MIME_TYPE="mime",MIME_TYPE_DIR="dir";
        }
    }
    static class Cursor implements AutoCloseable{
        long size=3;
        String name="Game.GBA",kind="application/octet-stream";
        boolean missing=false;
        boolean moveToFirst(){return !missing;}
        String getString(int column){return column==0?name:kind;}
        boolean isNull(int col){return size==-1;}
        long getLong(int column){return size;}
        public void close(){}
    }
    static class Activity{
        int opens, queries;
        Cursor row=new Cursor();
        boolean denied;
        InputStream stream;
        Activity getContentResolver(){return this;}
        Cursor query(Uri uri,String[] info,Object f,Object args,Object order){
            queries++;
            if(denied)throw new SecurityException();
            return row;
        }
        InputStream openInputStream(Uri uri){
            opens++;
            return stream!=null?stream:new ByteArrayInputStream("abc".getBytes(StandardCharsets.UTF_8));
        }
    }
    static String read(Activity a,Storage store){
        return RomFingerprint.read(a,store,ID,"GBA",URI,()->true);
    }
    public static void main(String[] args) {
        Storage store=new Storage();
        Activity a=new Activity();
        String expected="900150983cd24fb0d6963f7d28e17f72";
        assert read(a,store).equals(expected);
        a.row.size=-1;
        assert read(a,store).equals(expected);
        assert RomFingerprint.supported("N64","demo.z64");
        assert !RomFingerprint.supported("N64","demo.v64");
        assert !RomFingerprint.supported("N64","demo.n64");
        assert !RomFingerprint.supported("3DS","demo.3ds");
        assert !RomFingerprint.supported("GB","demo.gba");
        assert !RomFingerprint.supported("GBA","game.gba.zip");
        assert !RomFingerprint.supported("GBA","../game.gba");
        int before=a.queries;
        store.root=false; assert read(a,store).isEmpty();store.root=true;
        store.grant=false; assert read(a,store).isEmpty();store.grant=true;
        store.uri=null;assert read(a,store).isEmpty();store.uri=URI;
        assert RomFingerprint.read(a,store,"bad","GBA",URI,()->true).isEmpty();
        assert RomFingerprint.read(a,store,ID,"GBA","file:///etc/demo.gba",()->true).isEmpty();
        assert RomFingerprint.read(a,store,ID,"GBA",URI,()->false).isEmpty();
        assert a.queries==before;
        a.denied=true;assert read(a,store).isEmpty();a.denied=false;
        a.row.missing=true;assert read(a,store).isEmpty();a.row.missing=false;
        a.row.size=0;assert read(a,store).isEmpty();
        a.row.size=67108865;assert read(a,store).isEmpty();
        a.row.size=3;a.row.name="Game.zip";assert read(a,store).isEmpty();
        a.row.name="Game.gba";a.row.kind="dir";assert read(a,store).isEmpty();
        assert a.opens==2;
        a.row.kind="rom";a.row.size=2;assert read(a,store).isEmpty();
        a.row.size=4;assert read(a,store).isEmpty();
        a.row.size=-1;
        boolean[] closed={false};
        int[] bytes={0};
        a.stream=new InputStream(){
            public int read(){throw new AssertionError();}
            public int read(byte[] b,int off,int length){bytes[0]+=length;return length;}
            public void close(){closed[0]=true;}
        };
        assert RomFingerprint.read(a,store,ID,"GBA",URI,()->bytes[0]<1024).isEmpty();
        assert closed[0] && bytes[0]==65536;
        bytes[0]=0; closed[0]=false;
        assert read(a,store).isEmpty();
        assert closed[0] && bytes[0]==67108865;
        a.stream=new ByteArrayInputStream(new byte[4]){
            public int read(byte[] b,int off,int n){store.uri="other";return super.read(b,off,n);}
        };
        assert read(a,store).isEmpty();
        System.out.println("PASS raw cartridge checksums, SAF grants, cancellation, 64 MiB cap and stale profile");
    }
}
"""
with TemporaryDirectory() as tmp:
    file=Path(tmp)/'Probe.java'
    file.write_text(java)
    run(['javac','--release','17',file],check=True)
    run(['java','-ea','-cp',tmp,'Probe'],check=True)

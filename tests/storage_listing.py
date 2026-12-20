"""Compile the real Folder constructor, query checks and write path against a faulty SAF provider."""
from pathlib import Path
import shutil, subprocess,sys,tempfile
root = Path(__file__).resolve().parents[1]
src = ((Path(sys.argv[1]) if len(sys.argv)>1 else root)/"app/src/main/java/dev/thor/home/Storage.java").read_text()
query=src[src.index("    private Cursor query("):src.index("    private void walk(")]
folder=src[src.index("    private final class Folder {"):src.index("        // The slot and the Android tree pointer")]
fixture="""
import java.io.*;
import java.util.*;
import java.util.concurrent.*;
class Listing {
  boolean shelfOnly;
  final String NAME="ThorHomeV2";
  final String[] COLUMNS={};
  final int LIMIT=65536;
  static class Document { static final String MIME_TYPE_DIR="dir"; }
  static class DocumentsContract { static final String EXTRA_LOADING="loading", EXTRA_ERROR="error"; }
  static class CancellationSignal {}
  record Uri(String id){}
  String getTreeDocumentId(Uri tree){return "card";}
  String getDocumentId(Uri doc){return doc.id();}
  Uri buildDocumentUriUsingTree(Uri tree,String id){return new Uri(id);}
  Uri buildChildDocumentsUriUsingTree(Uri tree,String id){return new Uri(id);}
  String profileRootKey(String key){return key;}
  byte[] readLimited(InputStream in){throw new AssertionError();}
  File getFilesDir(){throw new AssertionError();}
  Listing activity=this,resolver=this;
  record Entry(String id,String name,String mime){}
  static final Entry DIR=new Entry("profile","ThorHomeV2","dir"),
      SLOT=new Entry("only-good-slot","profile1.bin","octets");
  static class CharArrayBuffer {
    char[] data;
    int sizeCopied;
    CharArrayBuffer(int size){data=new char[size];}
  }
  static class Cursor implements AutoCloseable {
    int strings,copies,visits;
    Set<CharArrayBuffer> buffers=new HashSet<>();
    List<Entry> rows; int i=-1,missing;boolean lateError,lateLoading,closed;
    Cursor(Entry... entries){rows=Arrays.asList(entries);}
    boolean moveToNext(){if(++i>=rows.size())return false;visits++;return true;}
    String cell(int c){Entry e=rows.get(i);return c==0?e.id:c==1?e.name:e.mime;}
    String getString(int c){strings++;return cell(c);}
    void copyStringToBuffer(int c,CharArrayBuffer buffer){
      copies++;
      buffers.add(buffer);
      String value=cell(c);
      buffer.sizeCopied=value==null?0:value.length();
      if(buffer.data.length<buffer.sizeCopied)buffer.data=new char[buffer.sizeCopied];
      if(value!=null)value.getChars(0,value.length(),buffer.data,0);
    }
    int getCount(){return rows.size()+missing;}
    Cursor getExtras(){return this;}
    boolean getBoolean(String key,boolean fallback){return i>=rows.size()&&lateLoading;}
    String getString(String key){return i>=rows.size()&&lateError?"interrupted":null;}
    public void close(){closed=true;}
  }
  Cursor parent=new Cursor(DIR),children=new Cursor(SLOT);
  int opens,creates;String createId="fresh";
  boolean renameDirectory,renameFile,detachFile,detachDirectory;
  Cursor query(Uri uri,String[] columns,Object a,Object b,Object unused,CancellationSignal t){
    Cursor c=uri.id.equals("card")?parent:children;
    c.i=-1;c.closed=false;return c;
  }
  Uri createDocument(Listing resolver,Uri parent,String mime,String name){
    creates++;
    boolean dir=mime.equals("dir");
    String id=dir?"profile":createId;
    Cursor entries=dir?this.parent:children;
    if(dir?renameDirectory:renameFile)name=dir?"ThorHomeV2 (1)":"profile0 (1).bin";
    if(!(dir?detachDirectory:detachFile)){
      entries.rows=new ArrayList<>(entries.rows);
      entries.rows.add(new Entry(id,name,mime));
    }
    return new Uri(id);
  }
  InputStream openInputStream(Uri uri){throw new AssertionError();}
  OutputStream openOutputStream(Uri uri,String mode){opens++;return new ByteArrayOutputStream();}
"""+query+folder+"""
  }
  void check(String test,boolean shouldPass,boolean write)throws Exception{
    boolean passed=true;
    try {
      Folder f=new Folder(new Uri("card"),true);
      if(write)f.put("profile0.bin",new byte[]{1});
      if(shouldPass && write && !new Folder(new Uri("card"),false).has("profile0.bin"))
        throw new AssertionError("new slot disappeared after reopen");
    } catch(IOException refused){passed=false;}
    if(passed!=shouldPass||opens!=(shouldPass&&write?1:0)||(!write&&creates!=0)
        ||!parent.closed||(children.i>=0&&!children.closed))
      throw new AssertionError(test+" accepted="+passed+" creates="+creates+" writes="+opens);
    System.out.println("PASS "+test);
  }
  void checkAdoption() throws Exception {
    Uri card=new Uri("card");
    Folder f=new Folder(card,true);
    java.lang.reflect.Method confirm=Folder.class.getDeclaredMethod("confirmSelection",Uri.class);
    confirm.invoke(f,card);
    children.rows=List.of(new Entry(SLOT.id,"profile1 (1).bin","octets"));
    try {confirm.invoke(f,card);throw new AssertionError("stale profile adoption");}
    catch(java.lang.reflect.InvocationTargetException expected){
      if(!(expected.getCause() instanceof IOException))throw expected;
    }
    try {f.put("profile1.bin",new byte[]{1});throw new AssertionError("cached alias truncated");}
    catch(IOException expected){if(opens!=0)throw new AssertionError();}
    System.out.println("PASS rename after open blocks pointer change and cached writes");
  }
  void refuseArtwork(Folder folder,String name,String test)throws Exception {
    int before=opens;
    try {folder.put(name,new byte[]{3});throw new AssertionError(test+" accepted");}
    catch(IOException expected){if(opens!=before)throw new AssertionError(test+" opened output");}
  }
  void checkWide()throws Exception {
    parent.rows=new ArrayList<>(parent.rows);
    children.rows=new ArrayList<>(children.rows);
    for(int i=0;i<1024;i++)parent.rows.add(new Entry("parent/"+i,"sibling-"+i,"dir"));
    for(int i=0;i<8192;i++)children.rows.add(new Entry("child/"+i,"auto-"+i+".bin","octets"));
    Folder folder=new Folder(new Uri("card"),false);
    parent.strings=children.strings=parent.visits=children.visits=0;
    String prefix="作品🎮/".repeat(48);
    int expectedRows=0;
    for(int i=0;i<64;i++){
      createId=prefix+i%32;
      folder.put("auto-"+new UUID(0,i%32)+".bin",new byte[]{1,2});
      expectedRows+=parent.rows.size()+children.rows.size();
    }
    int strings=parent.strings+children.strings;
    int buffers=parent.buffers.size()+children.buffers.size();
    System.out.println("Wide artwork: writes="+opens+" rows="+(parent.visits+children.visits)
        +" getString="+strings+" buffers="+buffers+" copies="+(parent.copies+children.copies));
    if(opens!=64||parent.visits+children.visits!=expectedRows||!parent.closed||!children.closed)
      throw new AssertionError("missed a full provider validation");
    if(strings>64*2||buffers>64*2||parent.copies+children.copies!=expectedRows*2)
      throw new AssertionError("per-sibling provider strings or buffers");
    String first="auto-"+new UUID(0,0)+".bin";
    children.rows.add(new Entry(prefix+"0","other.bin","octets"));
    refuseArtwork(folder,first,"trailing long ID alias");
    children.rows.set(children.rows.size()-1,new Entry(prefix+"9",first,"octets"));
    refuseArtwork(folder,first,"trailing name alias");
    children.rows.remove(children.rows.size()-1);
    children.lateLoading=true;
    refuseArtwork(folder,first,"late loading");
    children.lateLoading=false;
    children.missing=1;
    refuseArtwork(folder,first,"truncated list");
    children.missing=0;
    parent.lateError=true;
    refuseArtwork(folder,first,"late parent error");
    parent.lateError=false;
    parent.rows.add(new Entry("different","ThorHomeV2","dir"));
    refuseArtwork(folder,first,"trailing parent alias");
    System.out.println("PASS wide artwork checks both complete listings and refuses six late faults");
  }
  public static void main(String[] args)throws Exception {
    new Listing().checkWide();
    Listing a=new Listing();a.check("healthy rotation",true,true);
    a=new Listing();a.parent=new Cursor();a.children=new Cursor();a.check("empty root initialization",true,true);
    a=new Listing();a.renameFile=true;a.check("suffixed slot refused before writing",false,true);
    Folder reopened=a.new Folder(new Uri("card"),false);
    if(reopened.has("profile0.bin")||!reopened.has("profile1.bin"))throw new AssertionError("wrong fallback on reopen");
    System.out.println("PASS previous slot retained after rename and reopen");
    a=new Listing();a.parent=new Cursor();a.renameDirectory=true;a.check("suffixed directory",false,true);
    a=new Listing();a.parent=new Cursor();a.detachDirectory=true;a.check("detached directory",false,true);
    a=new Listing();a.detachFile=true;a.check("detached slot",false,true);
    a=new Listing();a.parent=new Cursor();a.parent.missing=1;a.check("hidden root cannot trigger creation",false,false);
    a=new Listing();a.parent.lateLoading=true;a.check("late loading after root match",false,false);
    a=new Listing();a.parent=new Cursor(DIR,new Entry("other","ThorHomeV2","dir"));a.check("two roots",false,false);
    a=new Listing();a.children=new Cursor();a.children.missing=1;a.check("truncated slots",false,false);
    a=new Listing();a.children.lateError=true;a.check("provider error at end",false,false);
    a=new Listing();a.children=new Cursor(SLOT,new Entry("other","profile1.bin","octets"));a.check("duplicate snapshot names",false,false);
    a=new Listing();a.children=new Cursor(SLOT,new Entry(SLOT.id,"profile0.bin","octets"));a.check("aliased snapshots",false,false);
    a=new Listing();a.children=new Cursor(new Entry("x","index0.bin","dir"));a.check("slot is a directory",false,false);
    a=new Listing();a.children=new Cursor(new Entry("x",null,"octets"));a.check("unknown file name",false,false);
    a=new Listing();a.createId=SLOT.id;a.check("aliased create cannot truncate good slot",false,true);
    a=new Listing();a.createId="card";a.check("root alias denied",false,true);
    new Listing().checkAdoption();
  }
}
"""
with tempfile.TemporaryDirectory() as tmp:
    path=Path(tmp)/"Listing.java"
    path.write_text(fixture)
    compiler=["javac"] if shutil.which("javac") else ["java","-m","jdk.compiler/com.sun.tools.javac.Main"]
    subprocess.run(compiler+[str(path)],check=True)
    subprocess.run(["java","-ea","-cp",tmp,"Listing"],check=True)

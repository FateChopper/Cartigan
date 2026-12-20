"""Host JVM test for the real importer with a temporary, read-only provider."""
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

java = Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home/PeanutFolder.java'
source = java.read_text()
fixture = """
import java.util.*;
import java.io.*;
""" + '\n'.join(line for line in source.splitlines() if line.startswith('import java.')) + """
class JSONException extends Exception {}
class JSONObject {
    Map<String,Object> map=new HashMap<>();
    JSONObject put(String key,Object value) throws JSONException { map.put(key,value); return this; }
    String getString(String key){return (String)map.get(key);}
    public String toString(){return map.toString();}
}
class JSONArray {
    List<Object> data=new ArrayList<>();
    void put(Object row){data.add(row);}
    int length(){return data.size();}
    public String toString(){return data.toString();}
}
record Uri(String id){String getScheme(){return "content";}}
class Document {
    static final String COLUMN_DOCUMENT_ID="id",COLUMN_DISPLAY_NAME="name",COLUMN_MIME_TYPE="type",COLUMN_SIZE="size",MIME_TYPE_DIR="dir";
}
class DocumentsContract {
    static final String EXTRA_LOADING="loading", EXTRA_ERROR="error";
    static boolean isTreeUri(Uri u){return u.id().equals("tree");}
    static String getTreeDocumentId(Uri u){return u.id();}
    static Uri buildChildDocumentsUriUsingTree(Uri u,String id){assert isTreeUri(u);return new Uri(id.equals("tree")?"children":id);}
    static Uri buildDocumentUriUsingTree(Uri u,String id){assert isTreeUri(u);return new Uri(id);}
}
class Intent {
    static final int FLAG_GRANT_READ_URI_PERMISSION=1;
    static final String ACTION_OPEN_DOCUMENT_TREE="tree";
    int flags;
    Intent(String a){assert a.equals("tree");}
    Intent addFlags(int f){flags|=f;return this;}
    int getFlags(){return flags;}
    Uri getData(){return new Uri("tree");}
}
class Activity {
    static final int RESULT_OK=-1;
    int request;
    Intent intent;
    ContentResolver provider=new ContentResolver();
    void startActivityForResult(Intent i,int code){assert i.flags==1;request=code;intent=i;}
    ContentResolver getContentResolver(){return provider;}
    boolean isDestroyed(){return false;}
    boolean isFinishing(){return false;}
    void runOnUiThread(Runnable task){task.run();}
}
class Cursor implements AutoCloseable {
    int row=-1;
    String[] names={"folder.nutshell","ignore.nup","large.nutshell","bad.nutshell","North [040074A01BF12000].nutshell","renamed.nutshell","new.nutshell"};
    boolean moveToNext(){return ++row<names.length;}
    String getString(int col){return col==1?names[row]:col==0?""+row:row==0?"dir":"file";}
    boolean isNull(int col){return row==4;}
    long getLong(int col){return row==2?999:0;}
    Cursor getExtras(){return this;}
    boolean containsKey(String k){return false;}
    boolean getBoolean(String k){return false;}
    public void close(){}
}
class ContentResolver {
    List<String> opened=new ArrayList<>();
    Cursor query(Uri uri,String[] cols,Object a,Object b,Object c){assert uri.id().equals("children");return new Cursor();}
    InputStream openInputStream(Uri uri) throws IOException {
        opened.add(uri.id());
        if(uri.id().equals("3"))throw new IOException();
        return Check.stream(Check.HEADER+(uri.id().equals("6")?"030074A01BF12000":Check.ID));
    }
}
""" + source[source.index('final class PeanutFolder'):] + r"""
class Check {
    static final String ID="040074a01bf12000", HEADER="Peanuts Native dev.nxnative.android.peanuts\n";
    static InputStream stream(String s){return new ByteArrayInputStream(s.getBytes(StandardCharsets.UTF_8));}
    static JSONObject parse(String name,String s)throws Exception{return PeanutFolder.parse(name+".nutshell",stream(s));}
    public static void main(String[] args)throws Exception{
        String standard="Snow ["+ID+"]";
        assert parse(standard,HEADER).getString("name").equals("Snow");
        assert parse("Renamed","\ufeff"+HEADER.trim()+"\r\n"+ID+"\r\n").getString("id").equals(ID.toUpperCase(Locale.ROOT));
        assert parse("a".repeat(79)+"🐈",HEADER+ID).getString("name").length()==79;
        for(String bad:List.of(HEADER+"F"+ID,HEADER+ID+"\nother",HEADER+"0000000000000000",
            HEADER+"not-an-id",HEADER.replace("android","androidx")+ID,HEADER.replace("peanuts","bad/name")+ID,
            HEADER.replace("peanuts","peanuts..beta")+ID,"Fake\n"+ID,""))assert parse(standard,bad)==null:bad;
        assert parse("Renamed",HEADER)==null;
        ByteArrayInputStream endless=new ByteArrayInputStream(new byte[9999]);
        assert PeanutFolder.parse("Long.nutshell",endless)==null && endless.available()==9999-513;

        Activity activity=new Activity();
        Object[] owner={new Object()};
        Queue<Runnable> jobs=new ArrayDeque<>();
        List<String> responses=new ArrayList<>();
        PeanutFolder picker=new PeanutFolder(activity,()->owner[0],jobs::add,(event,data)->responses.add(data));
        picker.open("1",false);
        assert !picker.result(2,-1,activity.intent);
        assert picker.result(activity.request,-1,activity.intent);
        assert activity.provider.opened.isEmpty();
        jobs.remove().run();
        assert activity.provider.opened.equals(List.of("3","4","5","6"));
        String ok=responses.remove(0);
        assert ok.contains("status=ok")&&ok.contains("name=North")&&ok.contains("name=new")&&ok.contains("skipped=3")&&!ok.contains("renamed"):ok;
        picker.open("2",false); picker.result(activity.request,0,null);
        assert responses.remove(0).contains("status=cancel");
        picker.open("3",false); picker.result(activity.request,-1,new Intent("tree"));
        assert responses.remove(0).contains("status=error");
        picker.open("4",false); picker.result(activity.request,-1,activity.intent);
        owner[0]=new Object(); jobs.remove().run();
        picker.open("5",false); picker.result(activity.request,-1,activity.intent);
        picker.cancel("5"); jobs.remove().run();
        picker.open("6",false); picker.close(); picker.result(activity.request,-1,activity.intent);
        assert responses.isEmpty()&&jobs.isEmpty()&&activity.provider.opened.size()==4;
        class MixedProvider extends ContentResolver {
            List<String> queries=new ArrayList<>();
            boolean denied, many, direct;
            Cursor query(Uri uri,String[] cols,Object a,Object b,Object c){
                queries.add(uri.id());
                if(uri.id().equals("children"))return new Cursor(){
                    { names=new String[]{"Frontend","fRoNtEnD","Other","Title.NUP","Game.xci","Frontend","Frontend","Original.nutshell"}; }
                    String getString(int col){
                        if(col==0)return new String[]{"export","export","unused","nup","xci","tree","restricted","original"}[row];
                        if(col==1)return names[row];
                        return row==3||row==4||row==7?"file":"dir";
                    }
                    boolean moveToNext(){return ++row<(direct?8:7);}
                };
                if(uri.id().equals("restricted"))throw new SecurityException();
                assert uri.id().equals("export"):uri;
                if(denied)return null;
                return new Cursor(){
                    boolean moveToNext(){return ++row<(many?2000:4);}
                    String getString(int col){
                        if(col==0)return "doc"+row;
                        if(col==1)return row==0?"Frontend":"Winter Sun.NUTSHELL";
                        return row==0?"dir":"file";
                    }
                    long getLong(int col){return 0;}
                };
            }
            InputStream openInputStream(Uri uri) throws IOException {
                assert uri.id().startsWith("doc")||uri.id().equals("original");
                opened.add(uri.id());
                if (direct && uri.id().equals("doc3"))
                    return Check.stream(Check.HEADER.replace("peanuts","play")+Check.ID);
                return Check.stream(uri.id().equals("doc2")?"malformed":Check.HEADER+
                    (uri.id().equals("original")?"020074A01BF12000":Check.ID));
            }
        }
        MixedProvider provider=new MixedProvider();
        activity.provider=provider;
        picker.open("7",false); picker.result(activity.request,-1,activity.intent); jobs.remove().run();
        String recovered=responses.remove(0);
        assert provider.queries.equals(List.of("children","export","restricted")):provider.queries;
        assert provider.opened.equals(List.of("doc1","doc2","doc3")):provider.opened;
        for(String key:List.of("status=ok","nested=true","name=Winter Sun","duplicates=1","invalid=1",
                "skipped=3","unreadable=1","prepared=1","switchFiles=1","limited=false"))
            assert recovered.contains(key):recovered;
        assert !recovered.contains("restricted")&&!recovered.contains("export")&&!recovered.contains("Title.NUP");
        provider.denied=true;
        picker.open("8",false); picker.result(activity.request,-1,activity.intent); jobs.remove().run();
        assert responses.remove(0).contains("unreadable=2");
        provider.denied=false; provider.many=true; provider.opened.clear();
        picker.open("9",false); picker.result(activity.request,-1,activity.intent); jobs.remove().run();
        assert responses.remove(0).contains("limited=true")&&provider.opened.size()==1024;
        provider.direct=true; provider.queries.clear(); provider.opened.clear();
        picker.open("10",false); picker.result(activity.request,-1,activity.intent); jobs.remove().run();
        String directResult=responses.remove(0);
        assert directResult.contains("nested=false") && directResult.contains("moreFrontend=true");
        assert provider.queries.equals(List.of("children"))&&provider.opened.equals(List.of("original"));
        provider.many=false;provider.queries.clear();provider.opened.clear();
        picker.open("11",true);picker.result(activity.request,-1,activity.intent);jobs.remove().run();
        String both=responses.remove(0);
        assert both.contains("buildConflict=true")&&!recovered.contains("buildConflict"):both;
        assert provider.queries.equals(List.of("children","export","restricted"));
        assert provider.opened.equals(List.of("original","doc1","doc2","doc3"));
        for(String key:List.of("nested=true","moreFrontend=false","name=Original","name=Winter Sun","duplicates=1",
                "invalid=1","unreadable=1","limited=false"))assert both.contains(key):both;
        provider.many=true;provider.opened.clear();
        picker.open("12",true);picker.result(activity.request,-1,activity.intent);jobs.remove().run();
        assert responses.remove(0).contains("limited=true")&&provider.opened.size()==1024;
        provider.opened.clear();
        picker.open("13",true);picker.result(activity.request,-1,activity.intent);picker.cancel("13");
        jobs.remove().run();
        assert responses.isEmpty()&&provider.opened.isEmpty();

    }
}
"""
with TemporaryDirectory() as tmp:
    (Path(tmp)/'Check.java').write_text(fixture)
    subprocess.run(['javac','--release','17','Check.java'],cwd=tmp,check=True)
    subprocess.run(['java','-ea','Check'],cwd=tmp,check=True)
print('Peanuts folder passes · bounded parser, Frontend child recovery, partial access, temporary grant, deferred work, profile identity and cancellation')

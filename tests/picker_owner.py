"""Run real SAF picker callbacks with delayed writer and UI queues, no storage access."""
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

root = Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).resolve().parents[1]
source = (root/'app/src/main/java/dev/thor/home/Storage.java').read_text()

def section(begin, end):
    return source[source.index(begin):source.index(end, source.index(begin))]

start = '    private int pickerCode;' if '    private int pickerCode;' in source else '    private void pick(int code)'
java = """
import java.util.*;
import java.io.*;
class Picker {
""" + section('    private static final int ROMS', '    private static final int LIMIT') + """
    static class Activity { static final int RESULT_OK = -1; }
    static class ActivityNotFoundException extends RuntimeException {}
    record Uri(String path) {String getScheme(){return "content";}}
    static class Intent {
        static final int FLAG_GRANT_READ_URI_PERMISSION=1, FLAG_GRANT_WRITE_URI_PERMISSION=2,
            FLAG_GRANT_PERSISTABLE_URI_PERMISSION=4, FLAG_GRANT_PREFIX_URI_PERMISSION=8;
        static final String ACTION_OPEN_DOCUMENT="file",ACTION_OPEN_DOCUMENT_TREE="tree",CATEGORY_OPENABLE="open";
        int flags;
        String type,action;
        Uri data;
        Intent(String action){this.action=action;}
        Intent addCategory(String category){return this;}
        Intent setType(String type){this.type=type;return this;}
        Intent addFlags(int value){flags|=value;return this;}
        Uri getData(){return data;}
    }
    static class ContentResolver {static final String SCHEME_CONTENT="content";}
    static class Bitmap {
        static class CompressFormat {static final int JPEG=1;}
        boolean compress(int format,int quality,OutputStream stream){return true;}
    }
    static class ImageDecoder {
        static final int ALLOCATOR_SOFTWARE=1;
        static class Size {int getWidth(){return 1;} int getHeight(){return 1;}}
        static class Info {Size getSize(){return new Size();}}
        interface Decoder {void decode(ImageDecoder d,Info info,Object src);}
        static Object createSource(Object image){return image;}
        static Bitmap decodeBitmap(Object src,Decoder decoder)throws IOException{
            decoder.decode(new ImageDecoder(),new Info(),src);return new Bitmap();
        }
        void setAllocator(int allocator){}
        void setTargetSize(int x,int y){}
    }
    class Folder {
        int writes;
        void put(String name,byte[] bytes){writes++;}
    }
    interface Job {void run()throws Exception;}
    Deque<Job> writer=new ArrayDeque<>();
    Deque<Runnable> ui=new ArrayDeque<>();
    void queue(Deque<Job> worker,String name, Job job){worker.add(job);}
    void flush()throws Exception{while(!writer.isEmpty())writer.remove().run();}
    void runOnUiThread(Runnable callback){ui.add(callback);}
    void emit(String kind,String message){if(kind.equals("wallpaper"))wallpapers++;}
    Picker activity=this,resolver=this;
    Intent chosen, response=new Intent("");
    int lastRequest,grants,grantFlags,picks,scans,profiles,reads,wallpapers;
    boolean closed, unavailable, revoked, closeOnRead;
    Folder current=new Folder(), presented=current;
    Uri romTree=new Uri("root"),scanRoot;
    void startActivityForResult(Intent intent,int code){
        if(unavailable)throw new ActivityNotFoundException();
        picks++;lastRequest=code;chosen=intent;
    }
    void takePersistableUriPermission(Uri tree,int flags){grants++;grantFlags=flags;}
    InputStream openInputStream(Uri uri)throws IOException{reads++;return new ByteArrayInputStream(new byte[1]);}
    byte[] readLimited(InputStream in)throws IOException{if(closeOnRead)closed=true;return in.readAllBytes();}
    String hash(String id){return id;}
    void startScan(Uri root){scans++;scanRoot=root;}
    void selectProfile(Uri tree){profiles++;switchProfile();}
    void switchProfile(){presented=current=new Folder();}
    boolean sameRoot(){return !revoked;}
""" + section(start, '    private void publishInfo()') + section('    private void pick(int code)', '    private static boolean artworkFile(') + section('    void scan()', '    private void cancelScan()') + """
    void open(int code){
        response.data=new Uri("fixture");
        if(code==PROFILE)pickProfile();else if(code==ROMS)pickRoms();else pickWallpaper();
    }
    void accept(int code){assert result(code,Activity.RESULT_OK,response);}
    void noChange(){
        assert scans==0 && profiles==0 && grants==0 && reads==0 && (current==null || current.writes==0) && wallpapers==0
            : "Stale picker changed the next profile: scans="+scans+" grants="+grants+" reads="+reads;
    }
    void stale(int code,int when)throws Exception{
        Folder before=current;
        open(code);
        if(when==0)switchProfile();
        if(when==1)current=new Folder();
        if(when==2)closed=true;
        if(when==3)writer.add(this::switchProfile);
        accept(code);
        if(when==4)closed=true;
        flush(); noChange(); assert before.writes==0;
    }
    void valid(int code)throws Exception{
        open(code);assert lastRequest==code;
        if(code==WALLPAPER)assert chosen.type.equals("image/*") && chosen.flags==1;
        else assert chosen.flags==(code==PROFILE?15:13);
        assert !result(100,Activity.RESULT_OK,response);
        accept(code);accept(code);flush();
        if(code==WALLPAPER)assert reads==1 && current.writes==1 && wallpapers==1 && grants==0;
        else {
            assert grants==1;
            if(code==ROMS)assert scans==1 && scanRoot==response.data && grantFlags==1 && profiles==0;
            else assert profiles==1 && grantFlags==3 && scans==0;
        }
    }
    void interrupted(int code)throws Exception{
        open(code);assert result(code,0,null);accept(code);flush();noChange();
        open(code);assert result(code,-1,null);accept(code);flush();noChange();
        open(code);assert result(code,-1,new Intent(""));accept(code);flush();noChange();
        unavailable=true;open(code);unavailable=false;accept(code);flush();noChange();
        valid(code);
    }
    void repeatScan()throws Exception{
        writer.add(this::switchProfile);scan();flush();noChange();
        revoked=true;scan();flush();switchProfile();ui.remove().run();assert picks==0;
        scan();flush();ui.remove().run();assert lastRequest==ROMS;
        result(ROMS,0,null);revoked=false;scan();flush();assert scans==1 && scanRoot==romTree;
    }
    void interruptedSwitch()throws Exception{
        open(PROFILE);accept(PROFILE);
        open(ROMS);accept(ROMS);scan();
        open(WALLPAPER);accept(WALLPAPER);flush();
        assert profiles==1 && grants==1 && scans==0 && reads==0 && current.writes==0;
    }
    void startup()throws Exception{
        current=presented=null;
        pickRoms();pickWallpaper();scan();flush();assert picks==0;noChange();
        current=new Folder();pickRoms();scan();flush();assert picks==0;noChange();
        presented=current;open(ROMS);open(PROFILE);assert picks==1;
        accept(PROFILE);flush();noChange();
        accept(ROMS);flush();assert grants==1 && scans==1;
    }
    public static void main(String[] args)throws Exception{
        for(int code:new int[]{ROMS,PROFILE,WALLPAPER}){
            for(int i=0;i<5;i++)new Picker().stale(code,i);
            new Picker().valid(code);new Picker().interrupted(code);
            Picker recreated=new Picker();recreated.response.data=new Uri("old");
            recreated.accept(code);recreated.flush();recreated.noChange();
        }
        new Picker().repeatScan();new Picker().interruptedSwitch();new Picker().startup();
        Picker closed=new Picker();closed.closeOnRead=true;closed.open(WALLPAPER);
        closed.accept(WALLPAPER);closed.flush();assert closed.reads==1 && closed.current.writes==0;
    }
}
"""
with TemporaryDirectory() as tmp:
    path = Path(tmp)/'Picker.java'
    path.write_text(java)
    subprocess.run(['java','-ea','--source','17',path],check=True)
print("PASS owner-bound ROM, profile and wallpaper picker returns, slow SD switches, recreation, cancellation and rescan")

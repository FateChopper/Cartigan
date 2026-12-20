"""Exercise the actual ROM comparison, acceptance and cancellation paths using two paused queues."""
from pathlib import Path
import subprocess
import tempfile

java=Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
s=(java/'Storage.java').read_text()
def section(start,end):
    pos=s.index(start)
    return s[pos:s.index(end,pos)]
assert 'storage.hideScanReview();' in (java/'MainActivity.java').read_text()
assert 'indexedIds = current.romFiles.keySet();' in section('    private void publishRoms(', '    void save(String json)')
assert 'files.put(id,entry);' in section('    private void publishRoms(', '    void save(String json)')

preview=(java/'ScanPreview.java').read_text()
test="""import java.util.*;
import java.io.*;
import java.util.concurrent.atomic.AtomicReference;
class android {
    static class view {
        static class WindowManager {
            static class LayoutParams { static final int FLAG_SECURE=8192; }
            static class BadTokenException extends RuntimeException {}
        }
    }
}
class Review {
    interface Job {void run() throws Exception;}
    interface Action {void run(ConsoleDialog d,int which);}
    interface Dismiss {void run(ConsoleDialog d);}
    static class CancellationSignal {
        boolean cancelled;
        boolean isCanceled(){return cancelled;}
        void cancel(){cancelled=true;}
    }
    record Uri(String value) {}
    static class Document { static final String MIME_TYPE_DIR="dir"; }
    String getTreeDocumentId(Uri tree){assert tree==next;return tree.value();}
    Uri buildDocumentUriUsingTree(Uri tree,String id){assert tree.value().equals(id);return tree;}
    int fault,probes,closes;
    boolean onScanner;
    class Cursor implements AutoCloseable {
        public void close(){closes++;}
        boolean moveToFirst(){return fault!=2;}
        int getCount(){return fault==3?2:1;}
        String getString(int column){
            return switch(column){
                case 0 -> fault==4?"other":next.value();
                case 1 -> fault==5?null:fault==6?"Renamed":"Games";
                case 2 -> fault==7?"file":"dir";
                default -> throw new AssertionError();
            };
        }
    }
    Cursor query(Uri doc,CancellationSignal token) throws IOException {
        assert onScanner && token==activeScan.get() && !token.isCanceled() && doc==next;
        probes++;
        if(fault==1)throw new IOException("content://PRIVATE/offline");
        if(fault==8)throw new SecurityException("PRIVATE");
        if(fault==9)cancelScan();
        if(fault==10)granted=false;
        if(fault==11)current=presented=new Folder();
        return new Cursor();
    }
    void checkProvider(Cursor c)throws IOException {if(fault==12)throw new IOException("Loading");}
    static class JSONArray {
        List<String> ids;
        JSONArray(String all){ids=all.isEmpty()?List.of():List.of(all.split(","));}
        public String toString(){return String.join(",",ids);}
        int length(){return ids.size();}
        JSONObject getJSONObject(int i){return new JSONObject(ids.get(i));}
    }
    record JSONObject(String id) {String getString(String key){assert "id".equals(key);return id;}}
    // Model Android's streaming reader with one synthetic record at a time.
    // Assert the preview never requests a path or a URI as a display label.
    static class JsonReader implements AutoCloseable {
        static int visits;
        final String[] ids;
        int row,field;
        boolean inObject;
        JsonReader(StringReader r) throws IOException {
            StringBuilder text=new StringBuilder();
            for(int ch;(ch=r.read())>=0;)text.append((char)ch);
            ids=text.toString().split(",");
        }
        public void close(){}
        void beginArray(){visits=0;}
        void beginObject(){assert !inObject;inObject=true;field=0;visits++;}
        void endObject(){assert inObject && field==5;inObject=false;row++;}
        boolean hasNext(){return inObject?field<5:row<ids.length;}
        String nextName(){return List.of("uri","system","path","title","id").get(field++);}
        void skipValue(){assert field==1 || field==3;}
        String nextString(){
            String id=ids[row];
            if(field==5)return id;
            if(field==2)return id.equals("E")?"file:/PRIVATE":"GBA";
            assert field==4;
            return switch(id){
                case "B" -> "Blue"+(char)10+(char)0x202e+"Dawn";
                case "D" -> "content://PRIVATE/secret";
                case "E" -> "🌟".repeat(90);
                default -> "Title "+id;
            };
        }
    }


""" + preview[preview.index('final class ScanPreview'):] + """
    int reads;
    boolean unreadable;
    final class Folder {
        String reviewIndex() throws IOException {
            reads++;
            if (unreadable) throw new IOException("content://PRIVATE/hidden");
            return committed;
        }
        Set<String> blocked=new HashSet<>();
        void commitIndex(Uri root,String index,CancellationSignal token){
            assert !token.isCanceled() && this==current && this==presented && granted;
            writes++;linked=root;committed=index;
        }
    }
    static class ConsoleDialog {
        static class Builder {
            final ConsoleDialog d;
            Builder(Review activity){d=new ConsoleDialog(activity);}
            Builder setNegativeButton(String label,Action action){
                assert label.equals("Keep library") && action==null;
                return this;
            }
            Builder setNeutralButton(String label,Action action){
                assert label.equals("Replace list");
                d.yes=action;
                return this;
            }
            Builder setTitle(String title){assert title.equals("Review ROM scan");return this;}
            Builder setMessage(String message){d.message=message;return this;}
            ConsoleDialog create(){return d;}
        }
        Review ctx;
        String message;
        Action yes;
        Dismiss gone;
        boolean showing,safe,secure;
        ConsoleDialog getWindow(){return this;}
        void addFlags(int flags){assert flags==8192;secure=true;}
        ConsoleDialog(Review activity){ctx=activity;}
        void setOnDismissListener(Dismiss dismiss){gone=dismiss;}
        void show(){
            if(ctx.badWindow)throw new android.view.WindowManager.BadTokenException();
            showing=true;
        }
        void focusCancel(){assert showing;safe=true;}
        void dismiss(){
            if(!showing)return;
            showing=false;
            ctx.runOnUiThread(()->gone.run(this));
        }
        void accept(){
            assert showing;
            dismiss(); // ConsoleDialog closes before invoking its button listener.
            yes.run(this,-3);
        }
    }
    AtomicReference<CancellationSignal> activeScan=new AtomicReference<>();
    Review activity=this;
    Folder current=new Folder(),presented=current;
    Deque<Runnable> ui=new ArrayDeque<>();
    Deque<Job> writer=new ArrayDeque<>(),scanner=new ArrayDeque<>();
    Set<String> indexedIds=Set.of("A","B","C");
    int indexedTitles=3,writes,published,info;
    Uri original=new Uri("original"),linked=original,next=new Uri("next");
    boolean granted=true,closed,finishing,destroyed,focus=true,badWindow;
    String committed="A,B,C",status;
    boolean isFinishing(){return finishing;}
    boolean isDestroyed(){return destroyed;}
    boolean hasWindowFocus(){return focus;}
    boolean hasReadGrant(Uri root){return granted;}
    void queue(Deque<Job> worker,String task,Job job){if(!closed)worker.add(job);}
    void runOnUiThread(Runnable task){ui.add(task);}
    void publishInfo(){info++;}
    void publishRoms(JSONArray games){
        assert games.toString().equals(committed);
        published++;indexedTitles=games.length();indexedIds=new HashSet<>(games.ids);
    }
    void emit(String type,String text){if(type.equals("status"))status=text;}
    void flush()throws Exception{
        while(!writer.isEmpty() || !scanner.isEmpty()){
            if(!writer.isEmpty())writer.remove().run();
            if(!scanner.isEmpty()){
                onScanner=true;
                scanner.remove().run();
                onScanner=false;
            }
        }
    }
    void draw(){while(!ui.isEmpty())ui.remove().run();}
""" +section('    private boolean ownsRequest(', '    // The serial writer changes')+"""
    void submit(String data)throws Exception{
        cancelScan();
        CancellationSignal token=new CancellationSignal();
        activeScan.set(token);
        Uri root=next;
        String rootName="Games";
        JSONArray games=new JSONArray(data);
""" +section('        String index = games.toString();','    private static byte[] readLimited(')+"""
    void unchanged(){
        assert committed.equals("A,B,C") && indexedTitles==3 && linked==original;
        assert writes==0 && published==0 && info==0;
    }
    ConsoleDialog prompt(String candidate)throws Exception{
        submit(candidate);flush();draw();
        unchanged();
        assert review!=null && review.showing && review.safe && review.secure;
        return review;
    }
    void changed(String data){
        assert committed.equals(data) && linked==next;
        assert writes==1 && published==1 && info==1 && probes==1 && closes==1;
    }
    void cardFault(int issue,boolean reviewed)throws Exception {
        if(reviewed)prompt("A,C").accept();
        else submit("A,B,C,D");
        assert probes==0;
        fault=issue;
        flush();draw();unchanged();
        assert probes==1 && closes==(issue==1 || issue==8 ? 0 : 1);
        if(issue<=8 || issue==12){
            assert status.contains("Library kept") && !status.contains("PRIVATE");
            assert granted;  // The prior grant still exists.
        }
    }
    void supersededProbe()throws Exception {
        prompt("A,C").accept();
        assert scanner.size()==1 && writer.isEmpty();
        submit("A,B,C,X");
        flush();draw();changed("A,B,C,X");
    }
    void reject(int mode)throws Exception{
        ConsoleDialog old=prompt("C,B");
        assert old.message.contains("Title A  ·  GBA") && !old.message.contains("Title B");
        assert !old.message.contains("PRIVATE") && (status==null || !status.contains("Title A"));
        assert old.message.contains("Missing 1") && old.message.contains("New 0");
        switch(mode){
            case 0 -> old.dismiss(); // Keep or Back.
            case 1 -> hideScanReview();
            case 2 -> cancelScan();
            case 3 -> {closed=true;cancelScan();}
            case 4 -> {current=presented=new Folder();cancelScan();}
            case 5 -> {old.accept();granted=false;}
            case 6 -> {old.accept();current=presented=new Folder();}
            case 7 -> {old.accept();cancelScan();}
            case 8 -> {old.accept();closed=true;}
            case 9 -> {old.accept();presented=null;}
            default -> throw new AssertionError();
        }
        draw();flush();
        old.yes.run(old,-3); // Replayed listener after dismissal.
        flush();draw();unchanged();
    }
    void noWindow(int mode)throws Exception{
        submit("A");flush();
        switch(mode){
            case 0 -> finishing=true;
            case 1 -> destroyed=true;
            case 2 -> focus=false;
            case 3 -> badWindow=true;
            case 4 -> closed=true;
            case 5 -> cancelScan();
            case 6 -> current=presented=new Folder();
        }
        draw();assert review==null;unchanged();
    }
    void sample() throws Exception {
        // Reject damaged storage before opening any dialog, without logging a label.
        unreadable=true;submit("C");flush();draw();unchanged();
        assert reads==1 && review==null && !status.contains("PRIVATE");
        unreadable=false;reads=0;
        List<String> all=new ArrayList<>(List.of("A","B","C","D","E","F"));
        for(int i=0;i<10000;i++)all.add("G"+i);
        indexedIds=new HashSet<>(all);
        indexedTitles=all.size();
        committed=String.join(",",all);
        submit("X");flush();draw();
        assert review.safe && review.secure && reads==1 && JsonReader.visits==5;
        String body=review.message;
        assert body.contains("Title A") && body.contains("Blue Dawn") && body.contains("Title C");
        assert body.contains("Untitled") && body.contains("Unknown system");
        assert !body.contains("PRIVATE") && !body.contains("Title F") && body.contains("+ 10001 more");
        assert body.contains("🌟".repeat(36)+"…") && body.length()<400;
        review.dismiss();draw();assert !status.contains("Title A") && writes==0;
        submit("X");flush();
        current=presented=new Folder();
        draw();assert review==null && writes==0;
    }

    public static void main(String[] args)throws Exception{
        new Review().sample();
        for(int issue=1;issue<=12;issue++){
            new Review().cardFault(issue,true);
            new Review().cardFault(issue,false);
        }
        new Review().supersededProbe();
        System.out.println("PASS 24 interrupted root checks, delayed replacement, cancellation and newer scan");
        Review c=new Review();
        c.submit("");c.flush();c.draw();c.unchanged();assert c.review==null && c.reads==0;
        for(String data:List.of("B,A,C","C,A,B,D")){
            c=new Review();c.submit(data);c.flush();c.draw();c.changed(data);assert c.review==null && c.reads==0;
        }
        for(String data:List.of("B","A,C,X","A,C,X,Y","D,E,F")){
            c=new Review();ConsoleDialog d=c.prompt(data);
            d.accept();d.yes.run(d,-3);c.draw();c.flush();c.changed(data);
        }
        for(int i=0;i<10;i++)new Review().reject(i);
        for(int i=0;i<7;i++)new Review().noWindow(i);
        c=new Review();ConsoleDialog old=c.prompt("X,Y,C");
        assert old.message.contains("Missing 2") && old.message.contains("New 2");
        ConsoleDialog fresh=c.prompt("A,C");
        old.yes.run(old,-3);c.flush();c.unchanged();
        fresh.accept();c.flush();c.changed("A,C");
        System.out.println("PASS ROM scan review, equal-size swaps, additive scans, zero results, revoked grants, replay, pause and stale profiles");
    }
}
"""
with tempfile.TemporaryDirectory() as tmp:
    file=Path(tmp)/'Review.java'
    file.write_text(test)
    subprocess.run(['javac',str(file)],check=True)
    subprocess.run(['java','-ea','-cp',tmp,'Review'],check=True)

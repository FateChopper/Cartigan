"""Real catalogue orchestration, indexing, disk cache and publication against
deterministic HTTP, provider JSON, Android queue and local cartridge doubles.
No network, downloaded data, API credentials or Android runtime required.
"""
from pathlib import Path
import subprocess
import tempfile

home = Path(__file__).resolve().parents[1] / 'app/src/main/java/dev/thor/home'
services = (home/'Services.java').read_text()


def member(start):
    begin = services.index('    ' + start)
    stop = services.index('\n    }', begin)
    return services[begin:stop + 6] + '\n'


def definition(name):
    src = (home/(name+'.java')).read_text()
    return src[src.index('final class ' + name):]


java = r"""
package org.json;
import java.io.*;
import java.nio.file.*;
import java.nio.charset.StandardCharsets;
import java.util.*;
import java.util.regex.Pattern;
import java.util.function.*;

class JobTest {
    static final String FINGERPRINT = "abcdef0123456789abcdef0123456789";
    static class android {
        static class os {
            static class SystemClock {
                static long now=5000;
                static long elapsedRealtime(){return now;}
                static void sleep(long n){assert n>0 && n<=1100; now+=n;}
            }
        }
    }
    static class Uri {
        static String encode(String value){assert value.equals("demo key");return "demo%20key";}
    }
    static class ServiceError extends IOException {
        ServiceError(String s){super(s);}
    }
    static class RomFingerprint {
        static String read(JobTest a, JobTest storage, String id, String system, String uri,
                           BooleanSupplier active) {
            assert uri.equals(a.romUri(id)) && active.getAsBoolean();
            return FINGERPRINT;
        }
    }
    File cache;
    JobTest(File folder){cache=folder;}
    File getCacheDir(){return cache;}
    JobTest a=this, storage=this, dialog=this;
    Object current=new Object();
    Object profileIdentity(){return current;}
    boolean isDestroyed(){return false;}
    boolean isFinishing(){return false;}
    ScrapeRun scrape=new ScrapeRun();
    void scrapeProgress(int ticket,int done,int hits){
        assert hits<=done;
        scrape.update(ticket,done,hits,0);
    }
    int generation=8, calls, images;
    boolean stopRequest, switchProfile, corrupt, quota, failMedia, quotaMedia;
    String summary="";
    Queue<Runnable> queue=new ArrayDeque<>();
    void runOnUiThread(Runnable action){queue.add(action);}
    void drain(){while(!queue.isEmpty())queue.remove().run();}
    void reportFill(int ticket,Object profile,String method,String result){
        assert method.equals("By system");
        if(ticket==generation&&profile==current){summary=result;generation++;}
    }
    void setMessage(String s){assert !s.contains("content:") && !s.contains("demo key");}
    Map<String,JSONObject> data=new LinkedHashMap<>();
    Map<String,byte[]> covers=new LinkedHashMap<>();
    BiConsumer<String,String> event=(key,text)->{
        assert key.equals("metadata");
        JSONObject item=new JSONObject(text);
        assert "RetroAchievements".equals(item.opt("source"));
        assert data.put((String)item.opt("id"),item)==null;
    };
    String romUri(String id){
        return id.startsWith("local")?"content://private-storage/ROMs/"+id:null;
    }
    void saveAutomatic(Object profile,String id,byte[] bytes,boolean refresh){
        assert profile==current && !refresh;
        covers.put(id,bytes);
    }
    byte[] fetch(String url,String auth,int limit) throws IOException {
        assert auth==null && limit==8*1024*1024;
        String prefix="https://retroachievements.org/API/API_GetGameList.php?i=";
        assert url.startsWith(prefix);
        String query=url.substring(prefix.length());
        // No local file, ROM name, document ID or fingerprint may appear in HTTP.
        assert query.matches("[0-9]+(&h=1)?&y=demo%20key");
        calls++;
        if (stopRequest) generation++;
        if (switchProfile) current=new Object();
        if (quota) throw new ServiceError("Rate limit on lists");
        return (corrupt?"empty":query.split("&")[0]).getBytes(StandardCharsets.UTF_8);
    }
    byte[] coverBytes(String url) throws IOException {
        assert url.matches("https://media[.]retroachievements[.]org/Images/[0-9]+[.]png");
        images++;
        if (quotaMedia) throw new ServiceError("Rate limit on images");
        if (failMedia) throw new IOException();
        return new byte[]{1,2,3};
    }
""" + member('private static final class Scrape') + member('private static final class Lookup') + member(
    'private static final class Match') + member('private void publish(') + member(
    'private final class CatalogueJob') + r"""
    static Scrape row(String id,String title,String system,boolean metadata,boolean art){
        return new Scrape(id,title,system,!metadata,!metadata,!art,!art,false);
    }
    void run(Scrape... rows){
        Map<String,Scrape> batch=new LinkedHashMap<>();
        for(Scrape row:rows)batch.put(row.id,row);
        scrape.begin(generation,batch.size(),"By system");
        new CatalogueJob(generation,current,false,"demo key").run(batch);
    }
    static File folder() throws IOException {return Files.createTempDirectory(Path.of("."),"test-").toFile();}
    public static void main(String[] argv) throws Exception {
        File dir=folder();
        Scrape file=row("local-1","Private filename","GB",true,false);
        Scrape art=row("single-art","Gem (USA)","GB",false,true);
        Scrape duplicate=row("copy","Gem","GB",true,true);
        Scrape other=row("same-name","Gem","GBC",true,false);
        Scrape absent=row("missing","Gem 8","GB",true,true);
        Scrape skip=row("unknown","Gem","Switch",true,true);
        JobTest cold=new JobTest(dir);
        cold.run(file,art,duplicate,other,absent,skip);
        assert cold.data.isEmpty() && cold.covers.isEmpty();
        cold.drain();
        assert cold.calls==2 && cold.images==1;
        assert cold.data.keySet().equals(Set.of("local-1","copy","same-name"));
        assert cold.data.get("local-1").opt("title").equals("Gem");
        assert cold.data.get("copy").optLong("sourceId",0)==400;
        assert cold.data.get("same-name").optLong("sourceId",0)==600;
        assert cold.covers.keySet().equals(Set.of("single-art","copy"));
        assert cold.summary.contains("4 matched") && cold.summary.contains("1 by file");
        assert cold.summary.contains("2 left");
        assert android.os.SystemClock.now>=6750;

        JobTest warm=new JobTest(dir);
        warm.run(file,other);
        warm.drain();
        assert warm.calls==0 && warm.images==0 && warm.data.size()==2;
        assert warm.summary.contains("2 cached");
        CatalogueCache.save(dir,4,false,new byte[]{1});
        JobTest invalid=new JobTest(dir);
        invalid.run(duplicate);
        invalid.drain();
        assert invalid.calls==1 && invalid.images==1 && invalid.data.size()==1;
        assert new String(CatalogueCache.read(dir,4,false),StandardCharsets.UTF_8).equals("4");

        for (int failure=0;failure<4;failure++){
            JobTest stale=new JobTest(folder());
            stale.stopRequest=failure==0;
            stale.switchProfile=failure==1;
            stale.run(file);
            if (failure<2) assert CatalogueCache.read(stale.cache,4,true)==null;
            if (failure==2) stale.generation++;
            if (failure==3) stale.current=new Object();
            stale.drain();
            assert stale.data.isEmpty() && stale.covers.isEmpty();
        }

        JobTest offline=new JobTest(folder());
        offline.corrupt=true;
        offline.run(file,other,row("a","Gem","NES",true,false),row("b","Gem","SNES",true,false));
        offline.drain();
        assert offline.calls==3 && offline.summary.contains("Lists unavailable");
        assert CatalogueCache.read(offline.cache,4,true)==null && offline.data.isEmpty();
        for(boolean media:new boolean[]{false,true}){
            JobTest rate=new JobTest(folder());
            rate.quota=!media;
            rate.quotaMedia=media;
            rate.run(duplicate,other);
            rate.drain();
            assert rate.calls==1 && rate.images==(media?1:0);
            assert rate.summary.contains("Rate limit");
        }
        JobTest partial=new JobTest(folder());
        partial.failMedia=true;
        partial.run(duplicate);
        partial.drain();
        assert partial.data.size()==1 && partial.covers.isEmpty();
        assert partial.summary.contains("1 error");
        assert partial.summary.contains("1 left to fill");
        JobTest artOnly=new JobTest(folder());
        artOnly.failMedia=true;
        artOnly.run(art,row("local-art","Gem","GB",false,true));
        artOnly.drain();
        assert artOnly.data.isEmpty() && artOnly.covers.isEmpty() && artOnly.images==1;
        assert artOnly.summary.contains("0 matched") && artOnly.summary.contains("0 by file");
        assert artOnly.summary.contains("2 left to fill");
        JobTest repeated=new JobTest(folder());
        repeated.failMedia=true;
        Scrape[] six=new Scrape[6];
        for(int i=0;i<6;i++) six[i]=row("id"+i,i==0?"Gem":"Gem "+i,"GB",true,true);
        repeated.run(six);
        repeated.drain();
        assert repeated.images==5 && repeated.summary.contains("Repeated image errors");
        System.out.println("PASS catalogue controller, system isolation, local fingerprints, single icon per ID, " +
            "cache, URI exclusion, partial results, stale work, cancellation and quota stops");
    }
}

// Tokens stand in for JSON serialization. The provider fixture deliberately
// offers six games per system with identical titles across platforms.
class JSONException extends RuntimeException {}
class JSONObject {
    static Map<String,Map<String,Object>> saved=new HashMap<>();
    final Map<String,Object> fields=new HashMap<>();
    JSONObject(){}
    JSONObject(String token){fields.putAll(saved.get(token));}
    JSONObject put(String key,Object value){fields.put(key,value);return this;}
    Object opt(String key){return fields.get(key);}
    int optInt(String key,int fallback){return opt(key) instanceof Number n?n.intValue():fallback;}
    long optLong(String key,long fallback){return opt(key) instanceof Number n?n.longValue():fallback;}
    String optString(String key,String fallback){return opt(key) instanceof String s?s:fallback;}
    JSONArray optJSONArray(String key){return opt(key) instanceof JSONArray a?a:null;}
    public String toString(){
        String token="metadata-"+saved.size();
        saved.put(token,Map.copyOf(fields));
        return token;
    }
}
class JSONArray extends ArrayList<Object> {
    JSONArray(){}
    JSONArray(String payload){
        if(payload.equals("empty"))return;
        int console=Integer.parseInt(payload);
        for(int i=0;i<6;i++){
            int id=console*100+i;
            JSONArray hashes=new JSONArray();
            if(i==0)hashes.add(JobTest.FINGERPRINT);
            add(new JSONObject().put("ConsoleID",console).put("ID",id)
                .put("Title",i==0?"Gem":"Gem "+i).put("ImageIcon","/Images/"+id+".png")
                .put("Hashes",hashes));
        }
    }
    int length(){return size();}
    JSONObject optJSONObject(int i){return (JSONObject)get(i);}
    String optString(int i,String fallback){return get(i) instanceof String s?s:fallback;}
}
""" + definition('CatalogueCache') + definition('ScrapeNames') + definition('RaCatalogue') + definition('ScrapeRun')

with tempfile.TemporaryDirectory() as tmp:
    test = Path(tmp, 'JobTest.java')
    test.write_text(java)
    subprocess.run(['javac','--release','17','-d',tmp,str(test)],check=True,cwd=tmp)
    subprocess.run(['java','-ea','-cp',tmp,'org.json.JobTest'],check=True,cwd=tmp)

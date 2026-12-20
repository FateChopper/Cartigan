"""Test the actual grouped title-mode worker and cancellation with offline providers."""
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
        final boolean gridAccessDenied;
        ServiceError(String s){this(s,false);}
        ServiceError(String s,boolean key){super(s);gridAccessDenied=key;}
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
    String sourceOrder=ScrapeRun.DEFAULT;
    int generation=8, calls, images;
    boolean rejectKey, rejectImage, stopRequest, switchProfile, corrupt, quota, failMedia, quotaMedia;
    String summary="";
    Queue<Runnable> queue=new ArrayDeque<>();
    void runOnUiThread(Runnable action){queue.add(action);}
    void drain(){while(!queue.isEmpty())queue.remove().run();}
    void setMessage(String s){assert !s.contains("content:") && !s.contains("demo key");}
    Map<String,JSONObject> data=new LinkedHashMap<>();
    Map<String,byte[]> covers=new LinkedHashMap<>();
    BiConsumer<String,String> event=(key,text)->{
        if (key.equals("scrapeRun")) {
            if (text.contains("\tdone\t")) summary=text;
            return;
        }
        assert key.equals("metadata");
        JSONObject item=new JSONObject(text);
        assert "Steam".equals(item.opt("source"));
        assert data.put((String)item.opt("id"),item)==null;
    };
    String romUri(String id){
        return id.startsWith("local")?"content://private-storage/ROMs/"+id:null;
    }
    void saveAutomatic(Object profile,String id,byte[] bytes,boolean refresh){
        assert profile==current && !refresh;
        covers.put(id,bytes);
    }

    static class ConsoleDialog {
        static class Builder {
            String msg;
            BiConsumer<Object,Integer> stop;
            Builder(JobTest a){}
            Builder setTitle(String s){return this;}
            Builder setMessage(String s){msg=s;return this;}
            Builder setNegativeButton(String s,BiConsumer<Object,Integer> f){stop=f;return this;}
            Builder setPositiveButton(String s,BiConsumer<Object,Integer> f){return this;}
            Builder setOnCancelListener(Consumer<Object> f){return this;}
        }
    }
    void dismiss(){}
    void status(String s){summary=s;}
    ConsoleDialog.Builder panel;
    void show(ConsoleDialog.Builder b){panel=b;summary=b.msg;}
    JobTest worker=this,activeScrape;
    Runnable work;
    JobTest submit(Runnable r){work=r;return this;}
    boolean cancelled;
    void cancel(boolean b){cancelled=b;}
    boolean busy,filling;
    String grid="demo",username="",ra="";
    JSONArray recentArt(String u,String k) throws ServiceError {return null;}
    byte[] fallback(Scrape task,JSONArray recent,int ticket,Match match) throws Exception {
        images++;
        match.record("Steam",task.title,12,task.id,0);
        return new byte[]{2};
    }
    byte[] matchCover(Scrape task,String token,int ticket,Match match) throws Exception {
        calls++;
        if(stopRequest)cancelFill(generation);
        if(rejectKey||rejectImage)throw new ServiceError("Access denied",rejectKey);
        if(quota)throw new ServiceError("Rate limit reached");
        if(switchProfile)current=new Object();
        match.record("Steam",task.title,11,task.id,0);
        return task.art?new byte[]{1}:null;
    }
""" + member('private static final class Scrape') + member('private static final class Lookup') + member('private static java.util.Collection<Lookup> plan(') + member('private static final class Match') + member('private void publish(') + member('private void beginScrape(') + member('private void scrapeProgress(') + member('private void sendScrape(') + member('private void startTitleFill(') + member('private void cancelFill(') + member('private void stopFill(') + member('private void reportFill(') + member('private void invalidateRequests(') + r"""
    static Scrape row(String id,String title,String system,boolean m,boolean art){
        return new Scrape(id,title,system,!m,!m,!art,!art,false);
    }
    void run(){
        Map<String,Scrape> batch=new LinkedHashMap<>();
        batch.put("x",row("x","GEM","GB",true,false));
        batch.put("y",row("y","Gem","GB",false,true));
        batch.put("z",row("z","Gem","GBC",true,true));
        startTitleFill(batch,false,current);
        work.run();
    }
    public static void main(String[] args){
        JobTest fresh=new JobTest(null);
        fresh.run();fresh.drain();
        assert fresh.calls==2 && fresh.images==0;
        assert fresh.data.keySet().equals(Set.of("x","z"));
        assert fresh.covers.keySet().equals(Set.of("y","z"));
        assert fresh.summary.contains("3 matched") && fresh.summary.contains("0 left to fill") && fresh.summary.contains("2 title searches") && !fresh.filling;
        JobTest stop=new JobTest(null);
        stop.stopRequest=true;stop.run();stop.drain();
        assert stop.calls==1 && stop.cancelled && !stop.busy && stop.summary.contains("stopped") && stop.data.isEmpty() && stop.covers.isEmpty();
        JobTest lag=new JobTest(null);
        lag.run();lag.cancelFill(lag.generation);lag.drain();
        assert lag.calls==2 && lag.cancelled && !lag.busy && lag.summary.contains("stopped") && lag.data.isEmpty() && lag.covers.isEmpty();
        JobTest quota=new JobTest(null);
        quota.quota=true;quota.run();quota.drain();
        assert quota.calls==1 && quota.summary.contains("Rate limit") && quota.covers.isEmpty() && quota.data.isEmpty();
        JobTest denied=new JobTest(null);
        denied.rejectKey=true;denied.run();denied.drain();
        assert denied.calls==1 && denied.images==2 && denied.data.size()==2 && denied.covers.size()==2;
        assert denied.summary.contains("SteamGridDB denied access") && !denied.summary.contains("demo");
        assert denied.grid.equals("demo") && denied.summary.contains("3 matched");
        JobTest blockedImage=new JobTest(null);
        blockedImage.rejectImage=true;blockedImage.run();blockedImage.drain();
        assert blockedImage.calls==2 && blockedImage.images==2 && !blockedImage.summary.contains("denied access");
        JobTest alt=new JobTest(null);
        alt.grid="";alt.run();alt.drain();
        assert alt.calls==0 && alt.images==2 && alt.summary.contains("3 matched") && alt.data.size()==2 && alt.covers.size()==2;
        JobTest steam=new JobTest(null);
        steam.sourceOrder="sgr";steam.run();steam.drain();
        assert steam.calls==0 && steam.images==2 && steam.summary.contains("3 matched");
        JobTest switched=new JobTest(null);
        switched.switchProfile=true;switched.run();switched.drain();
        assert switched.calls==1 && switched.data.isEmpty() && switched.covers.isEmpty();
        System.out.println("PASS grouped title, publication, cancellation before and after queue, quota, fallback, profile. "+fresh.summary);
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

"""Run Cartigan's Java match and fallback against fixed public test titles only.
Pass the path to org.json (20250517) as the only argument. Uses curl as host
transport, the JDK for image decoding, and never opens an Android profile."""
from pathlib import Path
import tempfile,subprocess,sys
root=Path(__file__).resolve().parents[1]
src=root/'app/src/main/java/dev/thor/home'
s=(src/'Services.java').read_text()
def method(signature):
    a=s.index('    '+signature)
    return s[a:s.index('\n    }',a)+6]+'\n'
code=r'''
package dev.thor.home;
import java.util.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.net.URLEncoder;
import org.json.*;
import javax.imageio.ImageIO;
class Smoke {
    static class Uri {static String encode(String s){return URLEncoder.encode(s,StandardCharsets.UTF_8).replace("+","%20");}}
    static class RaCatalogue {static int console(String s){return 0;}}
    int generation=1;
    static int misses;
    static byte[] get(String url) throws Exception {
        String host=java.net.URI.create(url).getHost();
        if(!url.startsWith("https://")||!Set.of("store.steampowered.com","shared.fastly.steamstatic.com",
              "api.steampowered.com").contains(host))throw new IOException("Unexpected source");
        Process p=new ProcessBuilder("curl","-sS","--max-time","18","--max-filesize","5242880","-A","Cartigan/8 Android","-w","%{http_code}",url).start();
        byte[] data=p.getInputStream().readAllBytes();
        if(p.waitFor()!=0||data.length<3)throw new IOException("Transport failed");
        String code=new String(data,data.length-3,3,StandardCharsets.US_ASCII);
        if(code.equals("404")){misses++;throw new ServiceError("No matching result");}
        if(!code.equals("200"))throw new IOException(code);
        return Arrays.copyOf(data,data.length-3);
    }
    static JSONObject json(String url,String key)throws Exception{
        if(key!=null)throw new IOException("No credentials permitted");
        return new JSONObject(new String(get(url),StandardCharsets.UTF_8));
    }
    static byte[] coverBytes(String url)throws Exception {return get(url);}
''' + ''.join(method(m) for m in ['private static final class Scrape {','private static String text(','private static JSONObject exact(','private static final class Match {','private static final class ServiceError extends','private byte[] fallback(','private byte[] matchSteam(']) + s[s.index('    private byte[] steamCover('):s.index('    private void stopFill(')]+ r'''
    void check(String raw,long id) throws Exception {
        String title=ScrapeNames.clean(raw);
        byte[] data;
        int before=misses;
        if(raw.isEmpty()){
            data=steamCover(id,1);
            assert misses>before;
        }else{
            Scrape row=new Scrape("sample",title,"PC",false,false,false,false,false);
            Match m=new Match();
            data=fallback(row,null,1,m);
            assert m.metadata!=null : title;
            JSONObject result=new JSONObject(m.metadata);
            assert result.getLong("sourceId")==id: title;
        }
        assert data!=null: id;
        var bitmap=ImageIO.read(new ByteArrayInputStream(data));
        assert bitmap!=null && bitmap.getWidth()>0 && bitmap.getHeight()>bitmap.getWidth() && bitmap.getHeight()<=4096;
        System.out.println("PASS "+id+" "+(misses==before?"direct":"recovered")+" "+bitmap.getWidth()+"x"+bitmap.getHeight());
    }
    public static void main(String[] args)throws Exception{
        Smoke s=new Smoke();
        s.check("Portal (USA)",400);
        s.check("Stardew_Valley (USA) (En,Fr,De)",413150);
        s.check("Half-Life (Rev 1)",70);
        s.check("",1867240);
        s.check("",2623190);
    }
}
'''
with tempfile.TemporaryDirectory() as path:
    f=Path(path)/'Smoke.java';f.write_text(code)
    jar=Path(sys.argv[1]).resolve()
    subprocess.run(['javac','--release','17','-d',path,'-cp',str(jar),f,src/'ScrapeNames.java'],check=True)
    subprocess.run(['java','-ea','-cp',path+':'+str(jar),'dev.thor.home.Smoke'],check=True)

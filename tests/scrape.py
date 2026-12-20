"""Host-side checks of Java scrape planning, title validation and metadata parsing.
No credentials, HTTP requests or mock Android device session needed.
"""
from pathlib import Path
import tempfile
import subprocess
p = Path(__file__).resolve().parents[1]/'app/src/main/java/dev/thor/home'
src = (p/'Services.java').read_text()
storage = (p/'Storage.java').read_text()
def code(start,end):
    return src[src.index(start):src.index(end, src.index(start))]
java = r"""
import java.util.*;
class ScrapeTests {
    static class JSONObject {
        Map<String,Object> fields=new HashMap<>();
        JSONObject put(String key,Object value){fields.put(key,value);return this;}
        String optString(String key,String fallback){ return fields.getOrDefault(key,fallback).toString(); }
        boolean isNull(String key){return fields.get(key)==null;}
        public String toString(){return fields.toString();}
    }
    static class JSONArray {
        JSONObject[] values;
        JSONArray(JSONObject... items){values=items;}
        int length(){return values.length;}
        JSONObject optJSONObject(int i){return values[i];}
    }
""" + code('    private static String searchTitle','    void prepare(String json,boolean importFiles)') + code('    private static String text','    private static String points') + code('    private static JSONObject exact','    private static byte[] coverBytes') + code('    private static final class Match','    private byte[] fallback') + r"""
    static JSONObject row(String name){return new JSONObject().put("name",name);}
    static void matchCases() {
        String[][] pairs={
            {"Sky_River (USA, Europe) (En,Fr,De) (Rev 1.2) [!]", "Sky River"},
            {"Réseau: l’Orage (France)", "Reseau - L'Orage™"},
            {"Star Garden, The (Japan) (Disc 2 of 3)", "The Star Garden"},
            {"Shadow Vale, The - Echoes (USA) (Rev 1)", "The Shadow Vale: Echoes"},
            {"Shadow Vale, The: Echoes (Europe)", "The Shadow Vale - Echoes"},
            {"Shadow Vale, The : Echoes (Europe)", "The Shadow Vale - Echoes"},
            {"Co-Op, the — Chapter II (Disc 2)", "The Co-Op: Chapter II"},
            {"Vale,_The_-_Chapter_III_(Japan)", "The Vale: Chapter III"},
            {"Bluebird — Flight [Europe]", "Bluebird: Flight"},
            {"City Lights (Australia) (Revision A)", "City Lights"},
            {"Sky River (World) (En,Fr,Zh-Hans,Zh-Hant)", "Sky River"},
            {"Sky River (USA) (En-US, Fr-CA, Es-419, Pt-BR) [!]", "Sky River"},
            {"Sky River II (Japan) (zh-Hant) (Rev A)", "Sky River II"},
            {"Sky River II (Asia) (Ja,Ko,Zh-CN,Zh-TW,Th,Vi)", "Sky River II"},
            {"Sky River Plus (Europe) (Hu,En-GB,De,Pt-PT)", "Sky River Plus"},
            {"Sky River (Deluxe) (En-AU,Ms,Id)", "Sky River (Deluxe)"},
            {"Café® II (En)", "Cafe II"},
            {"Moon Gate [Japan] [Rev 2]", "Moon Gate"},
            {"Tomorrow 2.5 (Korea) (Ko,En)", "Tomorrow 2.5"},
            {"밤하늘 (Korea)", "밤하늘"},
            {"Pocket Star (USA) (Disc 1)", "Pocket Star"},
            {"Lighthouse (Deluxe Edition) (U)", "Lighthouse (Deluxe Edition)"},
            {"Aegis · 2+ (Japan, USA)", "Aegis · 2+"},
            {"Willow’s Edge (Canada)", "Willows Edge"},
            {"Streamline [!] (USA) (J)", "Streamline"}
        };
        String[][] different={
            {"Sky River 1","Sky River 2"},{"Café","Cafe II"},{"Café 2.5","Cafe 25"},
            {"River II","River III"},{"River","River+"},{"Wind & Sea","Wind Sea"},
            {"River (Deluxe)","River"},{"Café (Remake) (USA)","Cafe"},
            {"River (En,Fr,Zh-Hant,Demo)","River"},
            {"River (En,USA)","River"},
            {"River (En-ZZ)","River"},
            {"River (He)","River"},
            {"River (En, Zh-Hant, )","River"},
            {"River II (En-US,Fr-CA)","River"},
            {"River (Beta) (En,Pt-BR)","River"},
            {"River (1996)","River (2014)"},{"River (Demo)","River"},
            {"River (Beta)","River"},{"Racer [Hack]","Racer"},{"Gold 2","Gold 20"},
            {"Saga - End, The", "The Saga - End"},
            {"Saga: End, The", "The Saga: End"},
            {"Shadow Vale, The - Echoes 2", "The Shadow Vale - Echoes"},
            {"Shadow Vale, The - Echoes (Demo)", "The Shadow Vale - Echoes"},
            {"Pond: The Game","Pond"},{"Sky","Skyline"},{"A B","AB"},
            {"ガード","カート"},{"砂","沙"},{"../Private","Private"},
            {"River (USA)","River (Game of the Year)"}
        };
        for(String[] pair:pairs){
            JSONObject good=row(pair[1]);
            String query=searchTitle(pair[0]);
            verify(exact(new JSONArray(row(pair[1]+" 2"),null,good),query,"name")==good);
            verify(exact(new JSONArray(good,row(pair[1]+"®")),query,"name")==null);
        }
        for(String[] pair:different)
            verify(exact(new JSONArray(row(pair[1])),searchTitle(pair[0]),"name")==null);
        for(String bad:new String[]{"[!]","(Japan)","(Rev 1)","x\u202ey","\u0000foo"})
            verify(searchTitle(bad).isEmpty());
        verify(exact(null,"Racer","name")==null);
        verify(exact(new JSONArray(null,new JSONObject()),"Racer","name")==null);
        verify(exact(new JSONArray(row("!!!")),"","name")==null);
        long start=System.nanoTime();
        int hits=0;
        for(int i=0;i<20000;i++){
            String title = "Wonder Vale "+i;
            JSONObject correct=row(title);
            JSONArray mock=new JSONArray(row(title+" Deluxe"),row("Wonder Vale "+(i+1)),correct);
            if(exact(mock,searchTitle(title+" (USA) (En,Fr) [!]"),"name")==correct)hits++;
        }
        verify(hits==20000);
        System.out.println("Matched "+pairs.length+" equivalent pairs. Skipped "+pairs.length+
                " ambiguous pairs and "+different.length+" distinct pairs. "+
                hits+" synthetic three-candidate lookups in "+(System.nanoTime()-start)/1000000+
                " ms on the host JVM, excluding network and image work.");
    }
    static void verify(boolean test){if(!test)throw new AssertionError();}
    public static void main(String[] argv)throws Exception{
        for(int mode=0; mode<2;mode++) for(int metadata=0;metadata<3;metadata++) for(int art=0;art<3;art++){
            Scrape q=new Scrape("rom","Gem","GB",metadata>0,metadata==2,art>0,art==2,mode==1);
            boolean artwork=art==0||(mode==1&&art==1);
            boolean details=metadata==0||(mode==1&&metadata==1);
            verify(q.metadata==details && q.art==artwork && q.eligible()==(artwork||details));
        }
        verify("Gem".equals(searchTitle("Gem (USA) [!]")));
        for(String bad:new String[]{"../Gem","folder/game","file://secret","d:\\private","Hidden\nID",".","..","a".repeat(161)})
            verify(searchTitle(bad).isEmpty());
        JSONObject t=new JSONObject().put("name","Gem");
        verify(exact(new JSONArray(t),"gEM","name")==t);
        verify(exact(new JSONArray(t,t),"Gem","name")==null);
        verify(exact(new JSONArray(t),"Gem 2","name")==null);
        matchCases();
        List<Scrape> rows=new ArrayList<>();
        for(int i=0;i<2500;i++) for(String platform:new String[]{"GB","PS1"})
            for(int copy=0;copy<4;copy++) {
                String title=searchTitle("Twin "+i+" (USA) (Rev "+copy+")");
                rows.add(new Scrape("rom-"+rows.size(),title,platform,copy==1,false,copy!=1,copy==0,false));
            }
        Collection<Lookup> queries=plan(rows);
        verify(queries.size()==5000);
        Set<String> ids = new HashSet<>();
        int details=0,art=0;
        for(Lookup group:queries) {
            verify(group.request.art && group.members.size()==4);
            for(Scrape r:group.members) {
                verify(r.system.equals(group.request.system) && r.title.equals(group.request.title));
                verify(ids.add(r.id));
                if(r.art)art++;
                if(r.metadata)details++;
            }
        }
        verify(ids.size()==20000 && details==15000 && art==5000);
        for(String system:new String[]{"","Unknown","GB","GB","GB"})
            rows.add(new Scrape("rom-"+rows.size(),"Twin 2 Deluxe",system,false,false,false,false,false));
        verify(plan(rows).size()==5003);
        System.out.println("20,000 synthetic ROM rows, 5,000 per-system lookups. All IDs and eligibility preserved.");
        Match note=new Match();
        note.record("Steam","Gem",0,"rom",0);
        verify(note.metadata==null);
        note.record("SteamGridDB","Gem",8,"rom",946684800L);
        verify(note.metadata.contains("year=2000")&&note.metadata.contains("sourceId=8")&&note.metadata.contains("title=Gem"));
        String first=note.metadata;
        note.record("Steam","Gem",999,"rom",0);
        verify(first.equals(note.metadata));
        System.out.println("Passed 18 missing/refresh combinations and title, exact-match and metadata checks.");
    }
}
"""
java += (p/'ScrapeNames.java').read_text().split('package dev.thor.home;',1)[1]
with tempfile.TemporaryDirectory() as tmp:
    t = Path(tmp)/'ScrapeTests.java'
    t.write_text(java)
    subprocess.run(['java','--source','17',t],check=True)
# Consent, session invalidation and storage namespace invariants. Real Android QA still required.
assert 'setNegativeButton("Cancel",null)' in code('    void prepare(String json,boolean importFiles)','    private void confirmFill')
assert 'ticket!=generation' in code('    private void startFill','    private byte[] matchCover')
assert 'profile!=storage.profileIdentity()' in code('    private void startFill','    private byte[] matchCover')
assert 'target!=current || protectedArt(id)' in storage
assert 'target.put("auto-"+hash(id)' in storage
assert '(?:art|auto)' in storage
print('Static consent and storage guards present.')

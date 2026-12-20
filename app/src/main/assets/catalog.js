// Folder membership is generated independently of display names and positions.
(() => {
  const options=['Original','Title A–Z','Title Z–A','Recently played','Most played','System'];
  const lookup=(map,key)=>Object.prototype.hasOwnProperty.call(map,key)?map[key]:undefined;
  const byTitle=new Intl.Collator(undefined,{numeric:true,sensitivity:'base'}).compare;
  // Never widen a broken imported rule to the whole library.
  const shelfLimit=24;
  function shelfRules(p){
    const source=p.shelfSpecs, rows=[];
    if(!source||typeof source!=='object'||Array.isArray(source))return rows;
    for(const key of Object.keys(source)){
      const spec=source[key];
      if(!/^shelf:[a-z0-9_-]{1,40}$/.test(key)||!spec||typeof spec!=='object'||Array.isArray(spec))continue;
      const {name,systems,favorite,played,art,text}=spec;
      if(typeof name!=='string'||!name.trim()||name.length>32||typeof text!=='string'||text.length>64||
        !Array.isArray(systems)||systems.length>128||systems.some(x=>typeof x!=='string'||!x.trim()||x.length>100)||
        ![favorite,played,art].every(v=>['any','yes','no'].includes(v)))continue;
      rows.push([key,{name:name.trim(),systems:[...new Set(systems)],favorite,played,art,text:text.trim()}]);
      if(rows.length===shelfLimit)break;
    }
    return rows;
  }
  function shelfMatcher(p,spec,recent=new Set(p.recent)){
    const systems=new Set(spec.systems),needle=spec.text.toLowerCase();
    return (t,shared)=>{
      if(systems.size&&!systems.has(t.system))return false;
      if(spec.favorite!=='any'&&t.favorite!==(spec.favorite==='yes'))return false;
      if(spec.played!=='any'){
        const played=shared?.played??(Number(p.plays[t.id])>0||Number(p.playtime?.[t.id])>0||recent.has(t.id));
        if(shared)shared.played=played;
        if(played!==(spec.played==='yes'))return false;
      }
      if(spec.art!=='any'){
        const art=shared?.art??!!(t.hasArt||t.art||(p.covers&&lookup(p.covers,t.id)));
        if(shared)shared.art=art;
        if(art!==(spec.art==='yes'))return false;
      }
      if(!needle)return true;
      const value=shared?.words??[t.title,t.system,t.path||''].join(' ').toLowerCase();
      if(shared)shared.words=value;
      return value.includes(needle);
    };
  }
  // Both the editor and Home use the current, sorted folder as the source.
  // Keep a missing choice in the profile so a reconnected SD card can restore it.
  function folderSamples(titles,preferred){
    const valid=typeof preferred==='string' && preferred.trim() &&
      !/^(?:[a-z][a-z\d+.-]*:\/\/|data:|blob:|file:|content:|javascript:)/i.test(preferred.trim());
    const chosen=valid && titles.find(t=>t.id===preferred);
    const samples=chosen?[chosen]:[];
    for(const title of titles){
      if(!samples.some(t=>t.id===title.id))samples.push(title);
      if(samples.length===3)break;
    }
    return {cover:chosen?chosen.id:'',samples};
  }
  const searchText=t=>(t.title+' '+t.system).toLowerCase();
  function build(p,roms,apps,query){
    const all=roms.concat(apps),index=new Map(all.map(t=>[t.id,t]));
    const favorites=new Set(p.favorites), recent=new Map(p.recent.map((id,i)=>[id,i]));
    const groups=[],platforms=new Map();
    for(const t of all)t.favorite=favorites.has(t.id);
    for(const t of roms){
      if(!platforms.has(t.system))platforms.set(t.system,[]);
      platforms.get(t.system).push(t);
    }
    const comparators={
      'Title A–Z':(a,b)=>byTitle(a.title,b.title),
      'Title Z–A':(a,b)=>byTitle(b.title,a.title),
      'Recently played':(a,b)=>(recent.get(a.id)??Infinity)-(recent.get(b.id)??Infinity),
      'Most played':(a,b)=>(Number(p.plays[b.id])||0)-(Number(p.plays[a.id])||0),
      'System':(a,b)=>byTitle(a.system,b.system)||byTitle(a.title,b.title)
    };
    function add(key,name,list){
      const meta=lookup(p.folders,key)||{};
      const order=options.includes(meta.sort)?meta.sort:'Original';
      const titles=order==='Original'?list:list.slice().sort(comparators[order]);
      const label=typeof meta.label==='string'&&meta.label.trim()?meta.label.slice(0,32):name;
      const color=/^#[0-9a-f]{6}$/i.test(meta.color)?meta.color:'';
      const {cover,samples}=folderSamples(titles,lookup(meta,'cover'));
      groups.push({key,label,color,name,count:titles.length,cover,samples,titles,
        pinned:p.front.includes(key),sort:order,view:meta.view==='shelf'?'shelf':'grid'});
    }
    add('all','All games',roms);
    add('favorites','Favorites',all.filter(t=>t.favorite));
    add('recent','Recent',p.recent.map(id=>index.get(id)).filter(Boolean));
    if(Array.isArray(p.later)&&p.later.length){
      const queued=p.later.map(id=>index.get(id)).filter(t=>t&&t.system!=='Android');
      if(queued.length)add('later','Play later',queued);
    }
    add('media','Media',[]);
    groups[groups.length-1].count=5;
    // Title-ID links own no files. Keep them out of the ROM index, search,
    // automatic scraping and generic file-launch actions.
    const links=p.peanutHome!==false&&p.peanutLinks?Object.keys(p.peanutLinks).length:0;
    if(links){
      add('peanut-links','Peanuts links',[]);
      const folder=groups[groups.length-1];
      folder.count=links;
      folder.samples=(window.peanutInserts||[]).slice(0,links);
    }
    for(const [id,c] of Object.entries(p.collections)){
      if(!id.startsWith('set:')||typeof c?.name!=='string'||!Array.isArray(c.ids))continue;
      add(id,c.name,[...new Set(c.ids)].map(k=>index.get(k)).filter(Boolean));
    }
    // Normalize a title, system and path once per title, even with many rules.
    const rules=p.rules.map(rule=>({rule,needle:rule.toLowerCase(),hits:[]}));
    const shelves=shelfRules(p).map(([key,spec])=>({
      key,name:spec.name,match:shelfMatcher(p,spec,recent),hits:[]
    }));
    if(rules.length||shelves.length)for(const t of all){
      const facts={};
      if(rules.length){
        facts.words=[t.title,t.system,t.path||''].join(' ').toLowerCase();
        for(const r of rules)if(facts.words.includes(r.needle))r.hits.push(t);
      }
      for(const shelf of shelves)if(shelf.match(t,facts))shelf.hits.push(t);
    }
    for(const r of rules)add('rule:'+r.rule,r.rule,r.hits);
    for(const shelf of shelves)add(shelf.key,shelf.name,shelf.hits);
    for(const k of [...platforms.keys()].sort(byTitle))add('system:'+k,k,platforms.get(k));
    add('android','Android',apps);
    const priority=new Map([...new Set([...p.front,...(p.order||[])])].map((k,i)=>[k,i]));
    groups.sort((a,b)=>(priority.get(a.key)??Infinity)-(priority.get(b.key)??Infinity));
    if(query){
      const needle=query.toLowerCase();
      add('search','Results',all.filter(t=>searchText(t).includes(needle)));
      groups.unshift(groups.pop());
    }
    return {groups,pinned:p.pins.map(id=>index.get(id)).filter(Boolean)};
  }
  function layout(p,tv,home){
    const prefix=(tv?'tv':'hand')+(home?'Folders':'Games');
    const clamp=(x,a,b,fallback)=>Number.isInteger(x)&&x>=a&&x<=b?x:fallback;
    const compact=!tv&&typeof innerWidth==='number'&&innerWidth<560;
    const lower=!tv&&typeof document!=='undefined'&&document.documentElement?.dataset?.screen==='lower';
    const auto=lower?4:compact?(innerWidth<416?3:4):(home?4:5)-(tv?1:0);
    const cols=clamp(p.layout[prefix+'Cols'],home&&!tv?2:3,6,auto);
    const rows=clamp(p.layout[prefix+'Rows'],1,5,lower?3:2);
    return {cols,rows,prefix,size:cols*rows};
  }
  function step(i,n,key,cols,size){
    if(n<2)return 0;
    if(key==='prev'||key==='next'){
      const pages=Math.ceil(n/size);
      if(pages===1)return i;
      const next=(Math.floor(i/size)+(key==='prev'?-1:1)+pages)%pages;
      return Math.min(next*size+i%size,n-1);
    }
    if(key==='right'||key==='left')return (i+n+(key==='left'?-1:1))%n;
    if(key==='up')return i>=cols?i-cols:Math.min(n-1,Math.floor((n-1)/cols)*cols+i);
    if(i+cols<n)return i+cols;
    if(Math.floor(i/cols)<Math.floor((n-1)/cols))return n-1;
    return i%cols;
  }
  window.Catalog={build,searchText,layout,step,options,shelfRules,shelfMatcher,shelfLimit,folderSamples};
})();

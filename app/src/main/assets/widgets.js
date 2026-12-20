// Each extra widget returns text. The UI escapes every value before display.
(() => {
  const extras = {
    Nameplate: p=>p.signature||'Cartigan',
    Favorites: (_,s)=>(s.groups.find(g=>g.key==='favorites')?.count||0)+' favorites',
    Library: (_,s)=>(s.groups.find(g=>g.key==='all')?.count||0)+' games',
    Soundtrack: p=>p.music?Sound.nowPlaying():'Music off',
    'Last played': (p,s)=>p.journalPrivate?'Private':s.groups.find(g=>g.key==='recent')?.titles[0]?.title?.slice(0,26)||'No history',
    'Day of year': ()=>{
      const now=new Date(),year=now.getFullYear();
      return 'Day '+((Date.UTC(year,now.getMonth(),now.getDate())-Date.UTC(year,0,1))/86400000+1);
    }
  };
  // Cache per rebuilt folder, keeping the artwork render independent of library size.
  const progress = new WeakMap();
  const marked = ['Up next','Playing','On hold','Finished'];
  const positive = n=>Number.isSafeInteger(n)&&n>0;
  function folderProgress(p,group){
    if(!group?.titles?.length)return '';
    if(!progress.has(group)){
      const recent=new Set(p.recent);
      let count=0;
      for(const {id} of group.titles){
        if(positive(p.plays[id])||positive(p.playtime[id])||recent.has(id))count++;
      }
      progress.set(group,count+' / '+group.titles.length+' played');
    }
    return progress.get(group);
  }
  function status(p,t){
    const mark=p.journalEntries[t.id]?.state;
    if(marked.includes(mark))return mark;
    if(p.later.includes(t.id))return 'Play later';
    return positive(p.plays[t.id])||positive(p.playtime[t.id])||p.recent.includes(t.id)?'Played':'Unplayed';
  }
  // The artwork readout uses only aggregate counts and predefined status text.
  // No account names, notes, private activity, file locations or notification text.
  const glances = ['Off','Position','Library','Favorites','Soundtrack','Play time','Progress','Launch count'];
  function glance(p,{groups,home,folder,selected,items,t},kind=p.glance) {
    if(!home && p.gameGlance!=='Same as Home')kind=p.gameGlance;
    const count = key=>groups.find(g=>g.key===key)?.count || 0;
    switch(kind) {
      case 'Position':
        if(home) return 'Folder '+(folder+1)+' / '+groups.length;
        return items.length ? 'Game '+(selected+1)+' / '+items.length : 'Empty folder';
      case 'Library': return count('all').toLocaleString()+' games';
      case 'Favorites': return count('favorites').toLocaleString()+' favorites';
      case 'Soundtrack': return p.music ? Sound.nowPlaying() : 'Music off';
      case 'Progress':
        if(p.journalPrivate)return '';
        return home?folderProgress(p,groups[folder]):t?status(p,t):'';
      case 'Launch count': {
        if(p.journalPrivate||!t||home)return '';
        const count=positive(p.plays[t.id])?p.plays[t.id]:0;
        return count.toLocaleString()+(count===1?' launch':' launches');
      }
      case 'Play time':
        if(p.journalPrivate || !t)return '';
        return '≈ '+Social.format(p.playtime[t.id])+' played';
      default: return '';
    }
  }

  function editor(p,menu,preferences,back) {
    const copy = {glance:p.glance, gameGlance:p.gameGlance};
    const controls = [
      ['Home folders','glance',glances.filter(label=>!['Play time','Launch count'].includes(label))],
      ['Inside folders','gameGlance',['Same as Home',...glances]]
    ];
    function display(index) {
      const rows=controls.map(([name,key],i)=>[name,()=>move(i,1),p[key]]);
      rows.push(['Clear both',()=>{
        p.glance='Off';p.gameGlance='Same as Home';
        preferences();display(2);
      }],['Undo changes',()=>{Object.assign(p,copy);preferences();display(3);}]);
      const page=menu('Artwork screen',rows,back,index,
        'Left and Right change the readout. Progress shows games played or a title’s journal status. Private mode hides activity.');
      function move(i,step) {
        const [,key,list]=controls[i];
        const old=list.indexOf(p[key]);
        p[key]=list[(old+step+list.length)%list.length];
        preferences();display(i);
      }
      page.pad=(key,i)=>{
        if(i>1 || !['left','right'].includes(key))return false;
        Sound.play('move');move(i,key==='left'?-1:1);return true;
      };
    }
    display(0);
  }

  window.Widgets=Object.freeze({
    glances, glance, editor,
    names:['Clock','Battery','Date','Count',...Object.keys(extras)],
    values:(p,state)=>Object.fromEntries(p.widgets.filter(k=>Object.hasOwn(extras,k)).map(k=>[k,extras[k](p,state)]))
  });
})();

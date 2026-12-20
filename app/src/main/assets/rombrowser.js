// An in-memory view of the last successful scan. Paths are display data only.
// This module has no storage, profile, network or launch API.
window.RomBrowser=(()=>{
  const size=12;
  const compare=new Intl.Collator(undefined,{numeric:true,sensitivity:'base'}).compare;
  const fold=value=>value.normalize('NFD').replace(/[\u0300-\u036f]/g,'').toLowerCase();
  const parentOf=path=>path.slice(0,path.lastIndexOf('/',path.length-2)+1);

  function entry(game){
    let path=game.path;
    if(typeof path!=='string'||/^(?:[a-z][\w+.-]*:|[/\\])|(?:^|\/)\.{1,2}(?:\/|$)|[\x00-\x1f]/i.test(path))
      path='';
    path=path.replace(/\/{2,}/g,'/');
    const cut=path.lastIndexOf('/')+1;
    return {game,folder:path.slice(0,cut),file:path.slice(cut)||game.fileTitle||game.title};
  }
  function index(games){return games.map(entry);}

  // Materialize one directory at a time. Deep SD card paths do not require
  // recursion or an array of ancestors for each file.
  function list(entries,path,term){
    const branches=new Map(),games=[];
    const words=term?fold(term).split(/\s+/):[];
    let count=0;
    for(const item of entries){
      if(!item.folder.startsWith(path))continue;
      const relative=item.folder.slice(path.length);
      if(!term&&relative){
        const name=relative.slice(0,relative.indexOf('/'));
        branches.set(name,(branches.get(name)||0)+1);
      }else{
        const {game,file}=item;
        if(term){
          const text=fold([game.title,game.fileTitle,game.system,relative+file].join(' '));
          if(!words.every(word=>text.includes(word)))continue;
        }
        games.push({name:game.title,game,hint:relative+file,tag:game.system});
      }
      count++;
    }
    const folders=Array.from(branches,([name,n])=>({name,hint:n===1?'1 game':n+' games',tag:'Folder'}));
    const byName=(a,b)=>compare(a.name,b.name)||compare(a.hint,b.hint);
    return {count,rows:folders.sort(byName).concat(games.sort(byName))};
  }

  function open({source,alive,menu,field,highlight,say,back,select,origin,system}){
    // Scope only the directory index. Preserve the raw source identity so
    // a stale menu can't select an entry from a subsequent rescan.
    const build=list=>index(system?list.filter(game=>game.system===system):list);
    let snapshot=source(),entries=build(snapshot);
    let path=entries.find(e=>e.game===origin)?.folder||'',term='',page=0,view;
    let anchor=origin,preSearch;
    const current=panel=>alive()&&panel.isConnected;
    function refresh(){
      if(!alive())return;
      let moved=false;
      if(snapshot!==source()){
        snapshot=source();
        entries=build(snapshot);
        if(path&&!entries.some(e=>e.folder.startsWith(path))){
          path='';term='';page=0;anchor=null;preSearch=null;
          moved=true;
        }
      }
      view=list(entries,path,term);
      const position=anchor?view.rows.findIndex(row=>row.game?row.game.id===anchor.id:row.name===anchor):-1;
      if(position>=0)page=Math.floor(position/size);
      draw(position>=0?position%size:0);
      if(moved)say('Folder unavailable. Showing the current library.');
    }

    function leave(){
      if(term){
        term='';anchor=preSearch;preSearch=null;page=0;
      }else if(path){
        const parent=parentOf(path);
        anchor=path.slice(parent.length,-1);
        path=parent;page=0;
      }else return back();
      refresh();
    }

    function draw(offset=0){
      if(!alive())return;
      const pages=Math.max(1,Math.ceil(view.rows.length/size));
      page=Math.min(page,pages-1);
      const visible=view.rows.slice(page*size,(page+1)*size);
      const ready=()=>current(panel)&&snapshot===source();
      function turn(delta){
        if(!ready()||pages===1)return;
        page=(page+pages+delta)%pages;
        Sound.play('page');
        draw();
      }
      function search(){
        if(!ready())return;
        field('Search in folder',term,value=>{
          if(!alive())return;
          const text=value.trim();
          if(!text&&term)return leave();
          if(!term)preSearch=anchor;
          term=text;page=0;anchor=null;
          refresh();
        },refresh,'Search titles, systems and filenames in this folder and its subfolders.');
      }
      function jump(){
        if(!ready())return;
        field('Go to page',String(page+1),value=>{
          if(!alive())return;
          const n=Number(value);
          if(!Number.isInteger(n)||n<1||n>pages)return say('Choose a page from 1 to '+pages);
          anchor=null;page=n-1;refresh();
        },refresh,'Choose a page from 1 to '+pages+'.');
      }
      const rows=[['Search',search,'X']];
      if(pages>1)rows.push(['L',()=>turn(-1)],[(page+1)+' / '+pages,jump],['R',()=>turn(1)]);
      const first=rows.length;
      for(const row of visible)rows.push([row.name,()=>{
        if(!ready())return;
        if(row.game)return select(row.game);
        path+=row.name+'/';page=0;anchor=null;
        refresh();
      },row.hint]);
      const title=term?'Find “'+term+'”':path?path.slice(0,-1):system||'ROM folders';
      const selected=visible.length?first+offset:0;
      const panel=menu(title,rows,()=>{if(current(panel))leave();},selected);
      panel.className='rom-browser';
      const buttons=Array.from(panel.querySelectorAll('button'));
      const header=document.createElement('header'),tools=document.createElement('nav');
      const games=document.createElement('div'),count=document.createElement('output');
      count.textContent=String(view.count);
      count.setAttribute('aria-label',view.count+' games');
      const heading=panel.querySelector('h2');
      if(path&&!term){
        // Keep the leaf visible even when the full breadcrumb will not fit.
        const location=document.createElement('bdi');
        location.textContent=title;
        heading.replaceChildren(location);
        heading.dir='rtl';
      }
      header.append(heading,count,buttons.at(-1));
      tools.append(...buttons.slice(0,first));
      if(pages>1)['Previous page','Go to page','Next page'].forEach((name,i)=>buttons[i+1].setAttribute('aria-label',name));
      for(const [i,row] of visible.entries()){
        const button=buttons[first+i],tag=document.createElement('b');
        tag.textContent=row.tag;
        button.classList.toggle('branch',!row.game);
        button.append(tag);
        games.append(button);
      }
      if(!visible.length)games.textContent=term?'No games match. Press B to clear the search.':
        'No scanned games. Go back and choose a ROM folder.';
      panel.append(header,tools,games);
      panel.scrollTop=0;
      if(visible[offset])anchor=visible[offset].game||visible[offset].name;
      panel.addEventListener('focusin',e=>{
        const item=visible[buttons.indexOf(e.target)-first];
        if(item)anchor=item.game||item.name;
      });
      panel.pad=key=>{
        if(key==='x')search();
        else if(key==='l'||key==='r')turn(key==='l'?-1:1);
        else return false;
        return true;
      };
      panel.libraryChanged=()=>{if(snapshot!==source())refresh();};
      highlight(selected);
    }
    refresh();
  }
  return {open,entry};
})();

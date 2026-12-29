'use strict';
const get=id=>document.getElementById(id),tabs=[...document.querySelectorAll('[data-page]')];
const states=['Built','Part','Open'];
let data,items,refreshList,chosen=null,view='changes',filter='All',search='',busy=false;
function node(parent,tag,text,cls){
 const el=document.createElement(tag);if(cls)el.className=cls;
 if(text!==undefined)el.textContent=text;parent.append(el);return el;
}
const stamp=iso=>new Intl.DateTimeFormat(undefined,{month:'short',day:'numeric',hour:'numeric',minute:'2-digit',timeZoneName:'short'}).format(new Date(iso));
// R370 and older keep their first file names: 370top.webp, not R370top.webp.
const picture=(rev,screen)=>rev.id.replace('R','')+screen+'.webp';
function report(){
 const newest=data.revisions[0],rev=data.revisions.find(x=>x.id===chosen)||newest;
 get('rev').textContent=rev.id;get('state').textContent=rev.date&&rev!==newest?rev.tag+', '+stamp(rev.date):rev.tag;
 get('intro').textContent=rev.title;get('summary').textContent=rev.summary;
 get('caption').textContent=(rev.preview?'Classic · ':'Cartigan ')+rev.id;
 get('top').src=picture(rev,'top');get('lower').src=picture(rev,'lower');
 get('top').alt='Upper screen of Cartigan '+rev.id;get('lower').alt='Lower screen of Cartigan '+rev.id;
 get('updated').textContent='Log updated '+stamp(data.updated);
 // Only the newest build and the R builds can be played in the browser.
 const preview=get('preview');preview.hidden=!(rev.preview||rev===newest);
 preview.href=rev.preview||'../#play';preview.textContent=rev===newest?'Try the newest version ↗':'Try '+rev.id+' ↗';
 get('apk').hidden=rev!==newest;get('back').hidden=rev===newest;get('back').textContent='Back to '+newest.id;
 const now=items.filter(x=>states.includes(x.state)),count=s=>now.filter(x=>x.state===s).length;
 get('count').firstChild.textContent=count('Built')+' ';get('count').lastChild.textContent='of '+now.length+' built';
 for(const s of states)get(s.toLowerCase()).textContent=count(s);
 get('bar').style.width=count('Built')*100/now.length+'%';get('half').style.width=count('Part')*100/now.length+'%';
 get('pending').textContent=data.pending;
}
function wallOf(feed,revisions){
 const wall=node(feed,'div',undefined,'history');
 for(const rev of revisions){
  const b=node(wall,'button'),image=node(b,'img');image.alt='';image.loading='lazy';image.src=picture(rev,'top');
  node(b,'b',rev.id);node(b,'small',rev.title);
  b.onclick=()=>{chosen=rev===data.revisions[0]?null:rev.id;report();window.scrollTo(0,0);get('compare').focus({preventScroll:true})};
 }
}
function switchView(next,scroll=false){
 view=next;refreshList=null;
 for(const t of tabs)t.setAttribute('aria-pressed',String(t.dataset.page===view));
 const feed=get('feed');feed.replaceChildren();
 if(view==='changes'){
  for(const [title,build,description] of data.changes){
   const entry=node(feed,'article',undefined,'entry'),line=node(entry,'div',undefined,'row');
   node(line,'h3',title);node(line,'span',build,'stamp');
   node(entry,'p',description);
  }
 }else if(view==='history'){
  wallOf(feed,data.revisions.filter(r=>!r.preview));
  node(feed,'h2','Before the rebuild','earlier');
  const more=node(feed,'p','These can still be played in the browser. ','note');
  node(more,'a','Open the R370 page').href='./r370/';
  wallOf(feed,data.revisions.filter(r=>r.preview));
 }else{
  const input=node(feed,'input');input.type='search';input.setAttribute('aria-label','Search the checklist');input.placeholder='Search the checklist';input.value=search;
  const controls=node(feed,'div',undefined,'filter'),total=node(feed,'small'),rows=node(feed,'div');total.setAttribute('role','status');
  function list(){
   const expanded=new Set([...rows.querySelectorAll('details[open]')].map(el=>el.dataset.key));
   const focused=rows.contains(document.activeElement)?document.activeElement.closest('details')?.dataset.key:null;
   let target;
   rows.replaceChildren();
   for(const i of items){
    if(filter==='All'?i.state==='R370':i.state!==filter)continue;
    if(!(i.title+' '+i.text).toLowerCase().includes(search.toLowerCase()))continue;
    const row=node(rows,'details'),heading=node(row,'summary',i.title);
    row.dataset.key=i.id;row.open=expanded.has(i.id);
    if(focused===i.id)target=heading;
    node(heading,'small',i.state==='R370'?'Checked up to R370':i.state,'is'+i.state);node(row,'p',i.text)
   }
   if(focused)(target||input).focus({preventScroll:true});
   total.textContent=rows.children.length+(rows.children.length===1?' result':' results');
   for(const b of controls.children)b.setAttribute('aria-pressed',String(b.dataset.state===filter))
  }
  for(const [state,label] of [['All','All'],...states.map(s=>[s,s]),['R370','Checked up to R370']]){
   const b=node(controls,'button',label);b.dataset.state=state;b.onclick=()=>{filter=state;list()};
  }
  refreshList=list;input.oninput=()=>{search=input.value.trim();list()};list()
 }
 if(scroll)get('activity').scrollIntoView()
}
for(const t of tabs)t.onclick=()=>switchView(t.dataset.page);
get('compare').onclick=()=>{if(data){switchView('history',true);tabs[1].focus({preventScroll:true})}};
get('back').onclick=()=>{chosen=null;report();get('compare').focus({preventScroll:true})};
async function poll(){
 if(busy||document.hidden)return;
 busy=true;
 try{
  const response=await fetch('./log.json?t='+Math.floor(Date.now()/60000),{cache:'no-store'});
  if(!response.ok)throw Error('log');
  const update=await response.json();
  if(!Array.isArray(update.revisions)||!update.revisions.length||!Array.isArray(update.items)||!update.items.length||!update.revisions.every(r=>/^(R\d{3}|\d+\.\d+\.\d+)$/.test(r.id)&&(!r.preview||/^\.\/r\d{3}\.html(\?[a-z0-9=]+)?$/.test(r.preview))))throw Error('incomplete');
  if(data&&data.updated===update.updated){get('updated').textContent='Log updated '+stamp(data.updated);return}
  data=update;items=data.items;report();
  if(view==='list'&&refreshList)refreshList();else switchView(view)
 }catch{get('updated').textContent=data?'Offline · Last update '+stamp(data.updated):'Couldn’t load the log. Retrying in one minute.'}
 finally{busy=false}
}
poll();setInterval(poll,60000);document.addEventListener('visibilitychange',poll);

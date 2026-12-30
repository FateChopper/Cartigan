'use strict';
const get=id=>document.getElementById(id),tabs=[...document.querySelectorAll('[data-page]')];
let data,items,refreshList,chosen=null,view='changes',filter='Open',search='',pendingPoll=null;
function node(parent,tag,text,cls){
 const el=document.createElement(tag);if(cls)el.className=cls;
 if(text!==undefined)el.textContent=text;parent.append(el);return el;
}
const stamp=iso=>new Intl.DateTimeFormat(undefined,{month:'short',day:'numeric',hour:'numeric',minute:'2-digit',timeZoneName:'short'}).format(new Date(iso));
function report(){
 const rev=data.revisions.find(x=>x.number===chosen)||data.revisions[0];
 get('rev').textContent='R'+rev.number; get('state').textContent=rev.tag;
 get('intro').textContent=rev.title;get('summary').textContent=rev.summary;
 get('caption').textContent='Classic · R'+rev.number;
 for(const name of ['top','lower'])get(name).src=rev.number+name+'.webp';
 const latest=data.revisions[0];
 const linkFor=entry=>entry.preview+(entry.number===370?'?rev=883590a6':'');
 const preview=get('preview');preview.href=linkFor(rev);preview.textContent='Try R'+rev.number+' ↗';
 get('latest').href=linkFor(latest);get('latest').textContent='Play R'+latest.number;
 const checked=items.filter(x=>x.done).length;
 get('count').firstChild.textContent=checked+' ';get('count').lastChild.textContent='of '+items.length+' checked';
 get('done').textContent=checked;get('open').textContent=items.length-checked;
 get('bar').style.width=checked*100/items.length+'%';get('pending').textContent=data.pending;
}
function switchView(next,scroll=false){
 view=next;refreshList=null;
 for(const t of tabs)t.setAttribute('aria-pressed',String(t.dataset.page===view));
 const feed=get('feed');feed.replaceChildren();
 if(!data){
  node(feed,'p',get('updated').textContent).setAttribute('role','status');
  if(scroll)get('activity').scrollIntoView();
  return;
 }
 if(view==='changes'){
  for(const [title,stage,description] of data.changes){
   const entry=node(feed,'article',undefined,'entry'),line=node(entry,'div',undefined,'row');
   node(line,'h3',title);node(line,'span',stage,'stamp'+(stage==='In review'?' review':''));
   node(entry,'p',description);
  }
 }else if(view==='history'){
  const wall=node(feed,'div',undefined,'history');
  for(const rev of data.revisions){
   const b=node(wall,'button'),image=node(b,'img');image.alt='';image.loading='lazy';image.src=rev.number+'top.webp';
   b.dataset.revision=rev.number;
   node(b,'b','R'+rev.number);node(b,'small',rev.title);
   b.onclick=()=>{chosen=rev===data.revisions[0]?null:rev.number;report();window.scrollTo(0,0);get('compare').focus({preventScroll:true})};
  }
 }else{
  const input=node(feed,'input');input.type='search';input.setAttribute('aria-label','Search all checklist items');input.placeholder='Search by name or ID';input.value=search;
  const controls=node(feed,'div',undefined,'filter'),total=node(feed,'small'),rows=node(feed,'div');total.setAttribute('role','status');
  function list(){
   const expanded=new Set([...rows.querySelectorAll('details[open]')].map(el=>el.dataset.key));
   const focused=rows.contains(document.activeElement)?document.activeElement.closest('details')?.dataset.key:null;
   let target;
   rows.replaceChildren();
   for(const i of items){
    if(filter!=='All'&&i.done!==(filter==='Checked'))continue;
    const term=search.toLowerCase();
    if(/^task-\d+$/.test(term)?i.id!==term:!(i.id+' '+i.title+' '+i.text).toLowerCase().includes(term))continue;
    const row=node(rows,'details'),heading=node(row,'summary',i.title);
    row.dataset.key=i.id;row.open=expanded.has(i.id);
    if(focused===i.id)target=heading;
    node(heading,'small',i.id+' · '+(i.done?'Checked':'Open'));node(row,'p',i.text)
   }
   if(focused)(target||input).focus({preventScroll:true});
   total.textContent=rows.children.length+(rows.children.length===1?' result':' results');
   for(const b of controls.children)b.setAttribute('aria-pressed',String(b.textContent===filter))
  }
  for(const f of ['Open','Checked','All'])node(controls,'button',f).onclick=()=>{filter=f;list()};
  refreshList=list;input.oninput=()=>{search=input.value.trim();list()};list()
 }
 if(scroll)get('activity').scrollIntoView()
}
for(const t of tabs)t.onclick=()=>switchView(t.dataset.page);
get('compare').onclick=()=>{switchView('history',true);tabs[1].focus({preventScroll:true})};
// Validate the full snapshot before replacing a readable log or its active search.
function valid(update){
 const text=s=>typeof s==='string'&&s.trim().length>0;
 if(!update||!text(update.updated)||!Number.isFinite(Date.parse(update.updated))||
    !text(update.pending)||!Array.isArray(update.items)||update.items.length!==153||
    !Array.isArray(update.changes)||!update.changes.length||
    !update.changes.every(row=>Array.isArray(row)&&row.length===3&&row.every(text)))return false;
 const ids=new Set(update.items.map(i=>i?.id));
 for(let i=0;i<153;i++)if(!ids.has('task-'+i))return false;
 if(!update.items.every(i=>text(i.title)&&text(i.text)&&typeof i.done==='boolean'))return false;
 // This view belongs to the signed R370 archive. Keep older previews isolated.
 return Array.isArray(update.revisions)&&update.revisions.length===5&&
  update.revisions.every((r,i)=>r&&r.number===370-i&&[r.title,r.summary,r.tag].every(text)&&
   r.preview==='./r'+r.number+'.html'+(i?'?v=isolated':''));
}
function offline(){
 get('updated').textContent=data?'Refresh unavailable · Last good log '+stamp(data.updated):'Couldn’t load the log. Retrying in one minute.';
 if(!data&&get('feed')?.firstChild)get('feed').firstChild.textContent=get('updated').textContent;
 if(get('retry'))get('retry').hidden=false;
}
function cancelPoll(){
 if(!pendingPoll)return;
 const request=pendingPoll;
 pendingPoll=null;
 clearTimeout(request.timer);
 request.controller?.abort();
}
async function poll(){
 if(pendingPoll||document.hidden)return;
 const request=pendingPoll={controller:typeof AbortController==='function'?new AbortController():null};
 // Also bound a stalled body read and browsers without abortable fetch.
 request.timer=setTimeout(()=>{
  if(request!==pendingPoll)return;
  cancelPoll();offline();
 },15000);
 try{
  const response=await fetch('./r370/log.json?t='+Math.floor(Date.now()/60000),{cache:'no-store',signal:request.controller?.signal});
  if(request!==pendingPoll)return;
  if(!response.ok)throw Error('log');
  const update=await response.json();
  if(request!==pendingPoll)return;
  if(!valid(update))throw Error('incomplete');
  if(data&&Date.parse(update.updated)<Date.parse(data.updated))throw Error('stale');
  if(document.activeElement===get('retry'))get('updated').focus({preventScroll:true});
  if(get('retry'))get('retry').hidden=true;
  get('updated').textContent='Log updated '+stamp(update.updated);
  if(data&&data.updated===update.updated)return;
  const activeRevision=document.activeElement?.dataset?.revision;
  data=update;items=data.items;report();
  if(view==='list'&&refreshList)refreshList();else switchView(view);
  if(view==='history'&&activeRevision)
   [...get('feed').querySelectorAll('[data-revision]')].find(b=>b.dataset.revision===activeRevision)?.focus({preventScroll:true});
 }catch{if(request===pendingPoll)offline()}
 finally{
  clearTimeout(request.timer);
  if(request===pendingPoll)pendingPoll=null;
 }
}
if(get('retry'))get('retry').onclick=poll;
poll();setInterval(poll,60000);document.addEventListener('visibilitychange',()=>document.hidden?cancelPoll():poll());

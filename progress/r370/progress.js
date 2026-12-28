'use strict';
const get=id=>document.getElementById(id),tabs=[...document.querySelectorAll('[data-page]')];
let data,items,refreshList,chosen=null,view='changes',filter='Open',search='',busy=false;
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
 get('updated').textContent='Log updated '+stamp(data.updated);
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
   total.textContent=rows.children.length+' results';
   for(const b of controls.children)b.setAttribute('aria-pressed',String(b.textContent===filter))
  }
  for(const f of ['Open','Checked','All'])node(controls,'button',f).onclick=()=>{filter=f;list()};
  refreshList=list;input.oninput=()=>{search=input.value.trim();list()};list()
 }
 if(scroll)get('activity').scrollIntoView()
}
for(const t of tabs)t.onclick=()=>switchView(t.dataset.page);
get('compare').onclick=()=>{if(data){switchView('history',true);tabs[1].focus({preventScroll:true})}};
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
async function poll(){
 if(busy||document.hidden)return;
 busy=true;
 try{
  const response=await fetch('./r370/log.json?t='+Math.floor(Date.now()/60000),{cache:'no-store'});
  if(!response.ok)throw Error('log');
  const update=await response.json();
  if(!valid(update))throw Error('incomplete');
  if(data&&Date.parse(update.updated)<Date.parse(data.updated))throw Error('stale');
  if(data&&data.updated===update.updated){get('updated').textContent='Log updated '+stamp(data.updated);return}
  data=update;items=data.items;report();
  if(view==='list'&&refreshList)refreshList();else switchView(view)
 }catch{get('updated').textContent=data?'Refresh unavailable · Last good log '+stamp(data.updated):'Couldn’t load the log. Retrying in one minute.'}
 finally{busy=false}
}
poll();setInterval(poll,60000);document.addEventListener('visibilitychange',poll);

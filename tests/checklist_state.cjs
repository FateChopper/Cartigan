const fs=require('node:fs'), assert=require('node:assert/strict'), vm=require('node:vm');
const html=fs.readFileSync('checklist.html','utf8'), doc=fs.readFileSync('REQUIREMENTS.md','utf8');
const source=html.split('<script>')[1].split('</script>')[0];
const digest=require('node:crypto').createHash('sha256').update(source).digest('base64');
assert(html.includes("script-src 'sha256-"+digest+"'"),'Recompute the checklist script hash after updating the data.');
const memory=new Map();
let result;
const load=()=>{
 const nodes=new Map();
 class Element{
    constructor(){ this.dataset={}; this.attributes={}; this.value=''; this.textContent=''; this.children=[]; }
    setAttribute(k,v){ this.attributes[k]=v; }
    getAttribute(k){ return this.attributes[k]; }
    append(n){ this.children.push(n); }
    add(n){ this.children.push(n); }
    click(){ if(this.onclick) this.onclick(); }
    scrollIntoView(){}
    focus(){}
 }
 const el=id=>{ if(!nodes.has(id)) nodes.set(id,new Element()); return nodes.get(id); };
 el('stats').nextElementSibling=new Element();
 let nav=[...html.matchAll(/data-revision="(\d+)"/g)].map(([_,id])=>{let e=el('rev'+id);e.dataset.revision=id;return e;});
 let filters=['all','open','done'].map(id=>{let e=el(id); e.dataset.show=id;return e;});
 const context={Option:Element,document:{getElementById:el,createElement:()=>new Element(),querySelectorAll:s=>s==='[data-revision]'?nav:filters,querySelector:s=>el('all')},
 localStorage:{getItem:k=>memory.get(k),setItem:(k,v)=>memory.set(k,v)}, confirm:()=>true,
 setTimeout:()=>{},Blob,URL:{createObjectURL:b=>{result=b;return 'blob://test';}}};
 vm.createContext(context);
 vm.runInContext(source,context);
 const run=code=>vm.runInContext(code,context);
 return {run,el};
};
(async()=>{
 const {run,el}=load();
 const rows=JSON.parse(run('JSON.stringify(items)'));
 const checked=doc.split('- [x] **').length-1;
 const open=doc.split('- [ ] **').length-1;
 assert.equal(checked+open,153);
 assert.deepEqual(new Set(rows.map(x=>x.id)),new Set(Array.from({length:153},(_,i)=>'task-'+i)));
 assert.equal(rows.length,153);
 assert.equal(rows.filter(x=>x.done).length,checked);
 assert.equal(rows.filter(x=>x.scope==='software').length,90);
 assert.equal(rows.filter(x=>x.scope==='acceptance').length,63);
 assert.equal(rows.filter(x=>x.scope==='acceptance'&&x.done).length,0);
 assert.equal(checked,90);
 assert(html.includes('id="software">'+checked+' / 90'));
 assert(html.includes('id="openTotal">'+open+'<'));
 assert.equal(el('total').textContent,checked+' of 153 checked');
 assert.equal(el('softwareLeft').textContent,String(90-checked));
 assert.deepEqual(new Set(JSON.parse(run('JSON.stringify([...sessionById.keys()])'))),new Set(rows.filter(x=>x.scope==='acceptance').map(x=>x.id)));
 assert.equal(run('sessions.flatMap(x=>x[1]).length'),63);
 assert.equal(run('evidenceByGroup.size'),5);
 assert.equal(run("items.find(task=>task.id==='task-68').done"),false);
 assert.equal(run('groupButtons.reduce((sum,g)=>sum+parseInt(g.button.textContent),0)'),63);
 assert.equal(el('remaining').textContent,' · 63 open');
 for(let i=0;i<5;i++){
  run('groupButtons['+i+'].button.click()');
  assert.equal(el('count').textContent,run('sessions['+i+'][1].length')+' shown');
 }
 el('showOpen').click();assert.equal(el('count').textContent,open+' shown');
 el('related').click();assert.equal(el('count').textContent,'5 shown');
 assert(run("[...followupIds].every(id=>taskById.get(id).scope==='acceptance'&&!taskById.get(id).done)"));
 el('jump').click(); assert.equal(el('count').textContent,'4 shown');
 assert.deepEqual(rows.slice(0,4).map(x=>x.id),['task-148','task-149','task-150','task-151']);
 for(const row of rows.slice(0,4)){
  assert(row.done&&row.scope==='software');
  assert(doc.includes('- [x] **'+row.title+'.** '+row.text));
 }
 assert.equal(el('area').value,'R363 · Alpha update checks');
 assert.deepEqual(rows.slice(12,17).map(x=>x.id),['task-135','task-136','task-137','task-138','task-139']);
 assert.equal(rows[16].title,'R360 · Showcase layout');
 assert.equal(rows[16].scope,'software');
 el('thor').click(); assert.equal(el('count').textContent,'14 shown');
 el('open').click(); assert.equal(el('count').textContent,open+' shown');
 el('openAcceptance').click(); assert.equal(el('count').textContent,'63 shown');
 el('openSoftware').click(); assert.equal(el('count').textContent,(90-checked)+' shown');
 el('openSoftware').click(); assert.equal(el('count').textContent,'153 shown');
 el('rev361').click(); assert(el('revisionNote').children.at(-1).includes('Tropic Rally'));
 el('rev360').click(); assert(el('revisionNote').children.at(-1).includes('timing report'));
 assert(el('revisionNote').children.at(-1).includes('Showcase'));
 for(const post of ['1yllzud/christmas_iisu','1ypimy1/zakuroishi_a_3ds_emulator_for_android_built_on']){
  assert(html.includes(post)&&doc.includes(post));
 }
 el('rev359').click(); assert(el('revisionNote').children.at(-1).includes('spacing between Classic folders'));
 assert.equal(run("items.filter(x=>x.section==='R359 · Lower screen spacing'&&x.done).length"),5);
 assert(run("taskById.get('task-58').text.includes('ZNeko Launcher')"));
 assert.equal((html.match(/<li><a target="_blank" rel="noopener noreferrer"/g)||[]).length,10);
 assert.equal(run("revisions.length"),366);
 assert(run("revisions.some(([id])=>id==='R20.1')"));
 el('rev358').click(); assert(el('revisionNote').children.at(-1).includes('Classic folders'));
 el('rev357').click(); assert(el('revisionNote').children.at(-1).includes('superseded')); assert(el('revisionNote').children.at(-1).includes('Pearl tiles'));
 el('rev356').click(); assert(el('revisionNote').children.at(-1).includes('game manuals'));
 el('rev355').click(); assert(el('revisionNote').children.at(-1).includes('game notes'));
 el('all').click();run("items.find(i=>i.id==='task-98').done=true");
 el('backup').click();const saved=JSON.parse(await result.text());
 assert.equal(saved.revision,365);assert.equal(saved.entries.length,153);
 const original={...saved,entries:saved.entries.filter(i=>i.id!=='task-152')};
 run("taskById.get('task-152').note='Compare the lower screen'");
 el('reviewFile').files=[new Blob([JSON.stringify(original)])];
 await el('reviewFile').onchange();
 assert(el('save').textContent.startsWith('Imported 152 tasks'));
 assert.equal(run("taskById.get('task-152').note"),'Compare the lower screen');
 assert.equal(run("taskById.get('task-152').done"),false);
 let older={...saved,revision:354,entries:saved.entries.filter(i=>parseInt(i.id.substring(5))<98)};
 older.entries.find(i=>i.id==='task-42').note='R354 draft';
 el('reviewFile').files=[new Blob([JSON.stringify(older)])];
 await el('reviewFile').onchange();
 assert(el('save').textContent.startsWith('Imported 98 tasks'));
 const fresh=load(); assert.equal(fresh.run("items.find(i=>i.id==='task-42').note"),'R354 draft');
 assert(fresh.run("items.find(i=>i.id==='task-98').done"));
 const previous={...saved,revision:356,entries:saved.entries.filter(t=>Number(t.id.slice(5))<122)};
 previous.entries.find(t=>t.id==='task-42').note='R356 notes';
 fresh.run("items.find(t=>t.id==='task-124').note='R357 only'");
 fresh.el('reviewFile').files=[new Blob([JSON.stringify(previous)])];
 await fresh.el('reviewFile').onchange();
 assert(fresh.el('save').textContent.startsWith('Imported 122 tasks'));
 const reloaded=load();
 assert.equal(reloaded.run("items.find(i=>i.id==='task-42').note"),'R356 notes');
 assert.equal(reloaded.run("items.find(i=>i.id==='task-124').note"),'R357 only');
 const malformed={...previous,entries:[...previous.entries,previous.entries[0]]};
 reloaded.el('reviewFile').files=[new Blob([JSON.stringify(malformed)])];
 await reloaded.el('reviewFile').onchange();
 assert(reloaded.el('save').textContent.startsWith('Could not read'));
 assert.equal(reloaded.run("items.find(i=>i.id==='task-124').note"),'R357 only');
 const prior={...saved,revision:357,entries:saved.entries.filter(t=>Number(t.id.slice(5))<125)};
 prior.entries.find(t=>t.id==='task-124').note='R357 restored';
 reloaded.run("items.find(t=>t.id==='task-129').note='R358 only'");
 reloaded.el('reviewFile').files=[new Blob([JSON.stringify(prior)])];
 await reloaded.el('reviewFile').onchange();
 assert(reloaded.el('save').textContent.startsWith('Imported 125 tasks'));
 const after=load();
 assert.equal(after.run("items.find(i=>i.id==='task-124').note"),'R357 restored');
 assert.equal(after.run("items.find(i=>i.id==='task-129').note"),'R358 only');
 const from358={...saved,revision:358,entries:saved.entries.filter(t=>Number(t.id.slice(5))<130)};
 from358.entries.find(t=>t.id==='task-129').note='R358 saved';
 after.run("items.find(t=>t.id==='task-133').note='R359 only'");
 const current=after.run("items.find(t=>t.id==='task-130').done");
 after.el('reviewFile').files=[new Blob([JSON.stringify(from358)])];
 await after.el('reviewFile').onchange();
 assert(after.el('save').textContent.startsWith('Imported 130 tasks'));
 const currentLoad=load();
 assert.equal(currentLoad.run("items.find(i=>i.id==='task-129').note"),'R358 saved');
 assert.equal(currentLoad.run("items.find(i=>i.id==='task-133').note"),'R359 only');
 assert.equal(currentLoad.run("items.find(i=>i.id==='task-130').done"),current);
 currentLoad.el('backup').click();
 const from359=JSON.parse(await result.text());
 from359.revision=359;
 from359.entries=from359.entries.filter(t=>Number(t.id.slice(5))<135);
 from359.entries.find(t=>t.id==='task-134').note='R359 references';
 currentLoad.run("items.find(t=>t.id==='task-138').note='R360 only'");
 currentLoad.run("items.find(t=>t.id==='task-139').note='Showcase only'");
 const status=currentLoad.run("items.find(t=>t.id==='task-135').done");
 currentLoad.el('reviewFile').files=[new Blob([JSON.stringify(from359)])];
 await currentLoad.el('reviewFile').onchange();
 assert(currentLoad.el('save').textContent.startsWith('Imported 135 tasks'));
 const restored=load();
 assert.equal(restored.run("items.find(i=>i.id==='task-134').note"),'R359 references');
 assert.equal(restored.run("items.find(i=>i.id==='task-138').note"),'R360 only');
 assert.equal(restored.run("items.find(i=>i.id==='task-135').done"),status);
 assert.equal(restored.run("items.find(i=>i.id==='task-139').note"),'Showcase only');
 restored.el('backup').click();
 const from360=JSON.parse(await result.text());
 from360.revision=360;
 from360.entries=from360.entries.filter(t=>Number(t.id.slice(5))<140);
 from360.entries.find(t=>t.id==='task-139').note='R360 shelf review';
 from360.entries.find(t=>t.id==='task-136').done=false;
 restored.run("taskById.get('task-140').note='R361 only'");
 restored.run("taskById.get('task-143').done=false");
 restored.el('reviewFile').files=[new Blob([JSON.stringify(from360)])];
 await restored.el('reviewFile').onchange();
 assert(restored.el('save').textContent.startsWith('Imported 140 tasks'));
 const migrated=load();
 assert.equal(migrated.run("taskById.get('task-139').note"),'R360 shelf review');
 assert.equal(migrated.run("taskById.get('task-136').done"),false);
 assert.equal(migrated.run("taskById.get('task-140').note"),'R361 only');
 assert.equal(migrated.run("taskById.get('task-143').done"),false);
 assert.equal(migrated.el('softwareLeft').textContent,'2');
 migrated.el('export').click();
 const exported=await result.text();
 assert(exported.startsWith('Cartigan R365'));
 for(const note of ['R357 restored','R358 saved','R359 only','R359 references','R360 only','R360 shelf review','R361 only'])assert(exported.includes(note),note);
 console.log('PASS checklist and Markdown counts, latest/open/Thor filters, navigation, backup, legacy import and retention using simulated DOM.');
})().catch(e=>{console.error(e);process.exitCode=1});

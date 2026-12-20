const fs=require('node:fs'), assert=require('node:assert/strict'), vm=require('node:vm');
const html=fs.readFileSync('checklist.html','utf8'), doc=fs.readFileSync('REQUIREMENTS.md','utf8');
const source=html.split('<script>')[1].split('</script>')[0];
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
 assert.equal(122,rows.length);
 assert.equal(new Set(rows.map(x=>x.id)).size,122);
 assert.equal(rows.filter(x=>x.done).length,53);
 assert.equal(rows.filter(x=>x.scope==='software').length,60);
 assert.equal(rows.filter(x=>x.scope==='acceptance').length,62);
 assert.equal(doc.split('- [x] **').length-1,53);
 assert.equal(doc.split('- [ ] **').length-1,69);
 assert.equal(el('total').textContent,'53 of 122 checked');
 el('jump').click(); assert.equal(el('count').textContent,'4 shown');
 el('thor').click(); assert.equal(el('count').textContent,'14 shown');
 el('open').click(); assert.equal(el('count').textContent,'69 shown');
 el('rev356').click(); assert(el('revisionNote').children.at(-1).includes('game manuals'));
 el('rev355').click(); assert(el('revisionNote').children.at(-1).includes('game notes'));
 el('all').click();run("items.find(i=>i.id==='task-98').done=true");
 el('backup').click();const saved=JSON.parse(await result.text());
 assert.equal(saved.revision,356);assert.equal(saved.entries.length,122);
 let older={...saved,revision:354,entries:saved.entries.filter(i=>parseInt(i.id.substring(5))<98)};
 older.entries.find(i=>i.id==='task-42').note='R354 draft';
 el('reviewFile').files=[new Blob([JSON.stringify(older)])];
 await el('reviewFile').onchange();
 assert(el('save').textContent.startsWith('Imported 98 tasks'));
 const fresh=load(); assert.equal(fresh.run("items.find(i=>i.id==='task-42').note"),'R354 draft');
 assert(fresh.run("items.find(i=>i.id==='task-98').done"));
 console.log('PASS checklist and Markdown counts, latest/open/Thor filters, navigation, backup, legacy import and retention using simulated DOM.');
})().catch(e=>{console.error(e);process.exitCode=1});

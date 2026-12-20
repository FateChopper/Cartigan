'use strict';
// Execute the actual notebook and wake handlers in a simulated companion.
const fs=require('node:fs'),assert=require('node:assert/strict'),vm=require('node:vm');
const html=fs.readFileSync('tools/playmat.html','utf8');
const code=html.split('<script>')[1].split('</script>')[0];
const byId=new Map(), timers=new Map();
let count=0;
class Element {
  constructor(){
    this.style={removeProperty(){},setProperty(){}};
    this.children=[]; this.dataset={}; this.attrs={}; this.value='';
    this.classes=new Set();
    this.classList={add:v=>this.classes.add(v),remove:v=>this.classes.delete(v),
      contains:v=>this.classes.has(v),toggle:(v,on)=>on?this.classes.add(v):this.classes.delete(v)};
  }
  set textContent(text){this.children=[];this.caption=text;}
  get textContent(){return this.caption||'';}
  append(...items){this.children.push(...items);}
  prepend(child){child.parentNode=this;this.children.unshift(child);}
  toggleAttribute(key,on){this.attrs[key]=on;}
  setAttribute(key,v){this.attrs[key]=v;}
  getAttribute(key){return this.attrs[key]??'12';}
  hasAttribute(key){return key==='data-confirm'?'confirm' in this.dataset:key in this.attrs;}
  getComputedTextLength(){return 32;}
  focus(){}
  querySelector(){return new Element();}
  querySelectorAll(){return [];}
}
const el=id=>byId.get(id);
for(const match of html.matchAll(/\sid="([^"]+)"/g))byId.set(match[1],new Element());
const document={getElementById:el,createElement:()=>new Element(),querySelector:()=>new Element(),
    body:new Element(),addEventListener(){}};
const window={addEventListener(){},devicePixelRatio:1};
const context={document,window,parent:window,ResizeObserver:class{observe(){}},
  getComputedStyle:()=>({getPropertyValue:()=>'#557799'}),
  matchMedia:()=>({matches:true,addEventListener(){}}),cancelAnimationFrame(){},
  setTimeout(fn,delay){timers.set(++count,{fn,delay});return count;},clearTimeout:id=>timers.delete(id)};
vm.runInNewContext(code,context);
const notebook={rows:[],draft:''};
window.showPlaymat({title:'Test game',system:'3DS',tools:true,dim:false,startBlack:true,labels:true,notebook});
assert.equal(el('veil').dataset.black,'');
el('veil').onclick();
assert.equal(el('veil').classList.contains('dimmed'),false);
el('opener').onclick();
el('notes-open').onclick();
const input=el('note-value');
input.value='  Κλειδί  ';
input.oninput();
[...timers.values()].find(t=>t.delay===5000).fn();
assert.equal(el('veil').dataset.black,'');
assert.equal(el('notes-panel').hidden,false);
el('veil').onclick();
assert.equal(input.value,'  Κλειδί  ');
el('note-compose').onsubmit({preventDefault(){}});
assert.equal(notebook.rows[0].text,'Κλειδί');
const [label,remove]=el('note-items').children[0].children;
const box=label.children[0];
box.checked=true;box.onchange();
assert.equal(el('notes-count').textContent,'1 / 1');
remove.onclick();
assert.equal(notebook.rows.length,1);
remove.onclick();
assert.equal(notebook.rows.length,0);
el('notes-back').onclick();
assert.equal(el('tools').hidden,false);
console.log('PASS notebook, Greek draft, black start and idle, wake, checklist, delete confirmation and back');

'use strict';
// Run the actual notebook, manual and wake handlers in a simulated companion.
const fs=require('node:fs'),assert=require('node:assert/strict'),vm=require('node:vm');
const html=fs.readFileSync('tools/playmat.html','utf8');
const code=html.split('<script>')[1].split('</script>')[0];
const byId=new Map(), timers=new Map();
let count=0;
class Element {
  constructor(){
    this.style={removeProperty(){},setProperty(){}};
    this.children=[]; this.dataset={}; this.attrs={}; this.value='';
    this.clientWidth=280;this.clientHeight=160;
    this.scrollLeft=this.scrollTop=0;
    this.classes=new Set();
    this.classList={add:v=>this.classes.add(v),remove:v=>this.classes.delete(v),
      contains:v=>this.classes.has(v),toggle:(v,on)=>on?this.classes.add(v):this.classes.delete(v)};
  }
  set textContent(text){this.children=[];this.caption=text;}
  get textContent(){return this.caption||'';}
  append(...items){this.children.push(...items);}
  prepend(child){child.parentNode=this;this.children.unshift(child);}
  toggleAttribute(key,on){if(on)this.attrs[key]='';else delete this.attrs[key];}
  setAttribute(key,v){this.attrs[key]=v;}
  getAttribute(key){return this.attrs[key]??'12';}
  hasAttribute(key){return key==='data-confirm'?'confirm' in this.dataset:key in this.attrs;}
  getComputedTextLength(){return 32;}
  getBoundingClientRect(){return {left:20,top:60,width:this.clientWidth,height:this.clientHeight};}
  contains(element){return element===this||this.children.includes(element);}
  setPointerCapture(id){this.pointer=id;}
  focus(){}
  querySelector(){return new Element();}
  querySelectorAll(){return [];}
}
const el=id=>byId.get(id);
for(const match of html.matchAll(/\sid="([^"]+)"/g))byId.set(match[1],new Element());
const handlers=new Map();
function onEvent(name,handler){
  if(!handlers.has(name))handlers.set(name,[]);
  handlers.get(name).push(handler);
}
function send(name,evt){for(const handler of handlers.get(name))handler(evt);}
const pages=Array.from(html.matchAll(/<article id="(guide-[a-z]+)"/g),m=>el(m[1]));
assert.equal(pages.length,5);
el('manual-pages').append(...pages);
const document={getElementById:el,createElement:()=>new Element(),querySelector:()=>new Element(),
    body:new Element(),addEventListener:onEvent};
const window={addEventListener(){},devicePixelRatio:1};
const context={document,window,innerWidth:320,parent:window,ResizeObserver:class{observe(){}},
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


// Page turns stay inside the reader. A swipe and the dimmer cannot dismiss it.
el('manual-open').onclick();
function expectGuide(index){
  assert.equal(el('manual-panel').hidden,false);
  assert.equal(el('tools').hidden,true);
  assert.equal(el('dock').hidden,true);
  assert.equal(el('status').hidden,true);
  assert.equal(el('manual-page').textContent,(index+1)+' / 5');
  assert.equal(el('manual-progress').value,index+1);
  assert.equal(el('manual-prev').disabled,index===0);
  assert.equal(el('manual-next').disabled,index===4);
  assert.equal(notebook.guidePage,index);
  assert.deepEqual(pages.filter(page=>!page.hidden),[pages[index]]);
}
expectGuide(0);
const arrow=key=>send('keydown',{key,target:el('manual-back'),preventDefault(){}});
arrow('ArrowLeft');
expectGuide(0);
el('manual-next').onclick();
expectGuide(1);
const reader=el('manual-pages');
let time=0;
function point(phase,x,y,extra={}){
  send('pointer'+phase,{pointerId:1,button:0,isPrimary:true,target:pages[notebook.guidePage],
    pointerType:'touch',clientY:y,clientX:x,timeStamp:time+=32,...extra});
}
function drag(x,y,endX,endY,extra){
  point('down',x,y,extra);
  point('move',endX,endY,extra);
  point('up',endX,endY,extra);
}
function twice(type){
  for(let i=0;i<2;++i)drag(170,150,170,150,{pointerType:type});
}
drag(60,110,280,110);
expectGuide(0);
drag(255,120,45,127,{pointerType:'mouse'});
expectGuide(1);
drag(80,100,105,106); // too short
drag(80,100,150,170); // diagonal
point('down',80,100);
point('move',81,135);
point('up',235,112); // began as a vertical scroll
drag(80,100,180,110,{target:el('manual-back')}); // controls don't turn pages
point('down',75,110);
point('cancel',75,110);
point('up',265,110);
point('down',75,110);
point('down',100,110,{pointerId:2,isPrimary:false});
point('up',265,110);
expectGuide(1);
drag(90,100,90,100);
time+=350;
drag(90,100,90,100); // separated taps
drag(245,100,245,100); // too far apart
assert(!reader.hasAttribute('data-zoom'));
twice('touch');
assert(reader.hasAttribute('data-zoom'));
assert.equal(reader.scrollLeft,160);
assert.equal(reader.scrollTop,100);
drag(90,110,210,150);
assert.equal(reader.scrollLeft,40);
assert.equal(reader.scrollTop,60);
expectGuide(1);
twice('mouse');
assert(!reader.hasAttribute('data-zoom'));
assert.equal(reader.scrollLeft+reader.scrollTop,0);
el('manual-zoom').onclick();
assert(reader.hasAttribute('data-zoom'));
arrow('ArrowRight');
assert.equal(reader.scrollLeft,210);
expectGuide(1);
el('manual-next').onclick();
assert.equal(reader.scrollLeft+reader.scrollTop,0);
assert(reader.hasAttribute('data-zoom'));
expectGuide(2);
arrow('PageUp');
el('manual-zoom').onclick();
expectGuide(1);
[...timers.values()].find(t=>t.delay===5000).fn();
assert.equal(el('veil').dataset.black,'');
arrow('ArrowRight');
expectGuide(1);
arrow('ArrowRight');
expectGuide(2);
twice('mouse');
assert(reader.hasAttribute('data-zoom'));
el('manual-back').onclick();
assert.equal(el('manual-panel').hidden,true);
assert.equal(el('tools').hidden,false);
assert.equal(el('dock').hidden,false);
el('manual-open').onclick();
expectGuide(2);
assert(!reader.hasAttribute('data-zoom'));
el('manual-next').onclick();
expectGuide(3);
el('manual-next').onclick();
arrow('ArrowRight');
expectGuide(4);
el('manual-prev').onclick();
expectGuide(3);
console.log('PASS manual page bounds, touch and mouse turns, double-tap zoom, pan, OLED wake and session bookmark');

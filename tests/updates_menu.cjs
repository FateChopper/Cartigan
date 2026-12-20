// Run the launcher offline. Only the WebView DOM and Android bridge are doubles.
const assert=require('node:assert/strict'), fs=require('node:fs'), vm=require('node:vm');
const dir=__dirname+'/../app/src/main/assets/';
async function launcher(android=true){
  let active;
  class Element {
    constructor(tag){this.tagName=tag.toUpperCase();this.children=[];this.hidden=true;}
    get firstElementChild(){return this.children[0];}
    append(...nodes){for(const n of nodes){this.children.push(n);n.parent=this;}}
    after(node){const list=this.parent.children;list.splice(list.indexOf(this)+1,0,node);}
    prepend(node){this.children.unshift(node);}
    replaceChildren(){this.children=[];}
    querySelector(sel){return this.children.find(n=>n.tagName===sel.toUpperCase())||null;}
    querySelectorAll(){return [];}
    setAttribute(k,v){this.attrs[k]=v;}
    scrollIntoView(){} focus(){active=this;this.onfocus?.();} click(){this.onclick();}
    classList={toggle(){},add(){}};attrs={};dataset={};style={setProperty(){},getPropertyValue(){return '#abcdef'}};
  }
  const main=new Element('main'),sheet=new Element('div'),calls=[];
  const env={console,Element,performance,matchMedia:()=>({matches:true}),addEventListener(){},
    localStorage:{getItem(){return '{"tourDone":true}';}},clearInterval(){},setInterval(){},clearTimeout(){},setTimeout(){},
    document:{querySelector(){return null;},body:new Element('body'),documentElement:new Element('html'),
      addEventListener(){},createElement:t=>new Element(t),createElementNS:(_,t)=>new Element(t),
      getElementById:id=>id==='home'?main:id==='sheet'?sheet:new Element('div')}};
  env.window=env;
  if(android)env.Thor={send(method,json){if(method==='updates')calls.push(JSON.parse(json).value);},buzz(){}};
  vm.createContext(env);
  for(const [,src,inline] of fs.readFileSync(dir+'index.html','utf8').matchAll(/<script(?: src="([^"]+)")?>([\s\S]*?)<\/script>/g)){
    vm.runInContext(src?fs.readFileSync(dir+src,'utf8'):inline,env,{filename:src||'preview'});
  }
  await Promise.resolve();
  if(android)env.receive('profile','{"boot":"Off","tourDone":true,"music":false}');
  const page=()=>sheet.firstElementChild;
  const button=name=>page().children.find(b=>b.tagName==='BUTTON'&&b.firstElementChild.textContent===name);
  const key=k=>env.receive('input',k);
  key('start');
  button('Software updates').click();
  return {calls,page,key,button,selected:()=>active.firstElementChild.textContent,
    receive:s=>env.receive('updates',JSON.stringify(s))};
}
async function run(){
  const preview=await launcher(false);
  assert.match(preview.page().querySelector('p').textContent,/offline/);
  assert.deepEqual(preview.calls,[]);
  const {calls,page,key,button,selected,receive}=await launcher();
  const state={version:'0.0.4',revision:355,auto:true,message:'Checking the feed'};
  const available={...state,latest:'v0.0.5',latestRevision:356,available:'v0.0.5',checked:1770000000000,phase:'available'};
  const ready={...available,available:'',ready:available.latest,phase:'ready'};
  assert.deepEqual(calls,['state']);
  receive({...state,supported:false});
  assert.equal(selected(),'Back');
  assert(!button('Check now'));
  receive({...state,review:true});
  assert.equal(selected(),'Back');
  assert(!button('Check now'));
  receive({...state,review:true,supported:true});
  assert.match(page().querySelector('p').textContent,/Review builds/);
  assert.equal(selected(),'Check now');
  receive(state);
  assert.equal(page().querySelector('dl').children[2].children[1].textContent,'Never');
  const stale=button('Check now'), old=page();
  key('a');key('a');
  receive({...state,phase:'checking'});
  key('a');
  receive(available);
  stale.click();old.refreshUpdates();
  assert.equal(selected(),'Check now');
  assert.deepEqual(calls,['state','check']);
  const facts=page().querySelector('dl').children.map(line=>line.children[1].textContent);
  assert.deepEqual(facts.slice(0,2),['0.0.4 · R355','v0.0.5 · R356']);
  assert.notEqual(facts[2],'Never');
  key('down');key('a');key('a');
  receive({...available,phase:'downloading',busy:true});
  key('a');
  assert.deepEqual(calls,['state','check','download']);
  receive({...available,phase:'failed',message:'Try again.'});
  assert.equal(selected(),'Download update');
  key('a');
  receive(ready);
  assert.equal(selected(),'Back');
  receive(ready);
  assert.equal(selected(),'Back');
  key('a');key('a');key('a');
  assert(!calls.includes('install')&&!calls.includes('discard'));
  assert.equal(selected(),'Software updates');
  key('a');
  assert.equal(selected(),'Back');
  key('down');key('a');
  assert(!calls.includes('install'),'A cached ready state cannot install before refresh');
  receive(state);
  key('up'); // Back to Automatic downloads.
  assert.equal(selected(),'Automatic downloads');
  receive(ready);
  assert.equal(selected(),'Automatic downloads');
  key('a');
  assert.equal(calls.at(-1),'toggle');
  receive({...ready,auto:false});
  assert.equal(selected(),'Automatic downloads');
  key('up');
  assert.equal(selected(),'Remove download');
  key('a');
  assert.equal(calls.at(-1),'discard');
  receive(available);
  receive(ready);
  assert.equal(selected(),'Back');
  key('down');
  assert.equal(selected(),'Install update');
  receive({...ready,ready:'v0.0.6'});
  assert.equal(selected(),'Back','Replacing the ready release requires a fresh selection');
  receive(ready);key('down');
  key('a');key('a');
  receive({...ready,phase:'installing'});
  assert.equal(calls.filter(k=>k==='install').length,1);
  key('b');
  receive(ready);
  assert.equal(selected(),'Software updates');
  console.log('PASS offline preview, review channel, versions, manual checks, retry, safe focus, held A, busy and stale callbacks');
}
run().catch(e=>{console.error(e);process.exitCode=1;});

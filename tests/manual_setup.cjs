// Exercise the shipped details, gamepad, menu and receive paths without Android.
'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm');
const read=name=>fs.readFileSync(__dirname+'/../app/src/main/assets/'+name,'utf8');

async function exercise(system,nativeRow){
  const calls=[],sessions=[],manuals=[];
  class Element {
    constructor(tag){this.tagName=tag.toUpperCase();this.children=[];this.hidden=true;}
    get firstElementChild(){return this.children[0];}
    append(...items){this.children.push(...items);}
    prepend(item){this.children.unshift(item);}
    replaceChildren(){this.children=[];}
    querySelector(tag){return this.children.find(el=>el.tagName===tag.toUpperCase())||null;}
    querySelectorAll(){return [];}
    focus(){document.activeElement=this;}
    click(){this.onclick();}
    setAttribute(){} scrollIntoView(){} setSelectionRange(){} select(){} before(){} after(){} addEventListener(){}
    classList={add(){},toggle(){}};
    style={setProperty(){},getPropertyValue(){return '#00aaaa'}};
    dataset={};
  }
  const sheet=new Element('div'),main=new Element('main');
  const document={body:new Element('body'),documentElement:new Element('html'),
    createElement:t=>new Element(t),createElementNS:(_,t)=>new Element(t),
    getElementById:id=>id==='sheet'?sheet:id==='home'?main:new Element('div'),
    addEventListener(){},querySelector(){return null;}};
  const profile=JSON.stringify({tourDone:true,boot:'Off',motion:false,music:false});
  const env={document,Element,console,performance,localStorage:{getItem:()=>profile},
    matchMedia:()=>({matches:true}),setTimeout(){},clearTimeout(){},setInterval(){},clearInterval(){},addEventListener(){}};
  env.window=env;
  if(system)env.Thor={send(command,raw,session){
    calls.push(command);
    if(command==='manual'){manuals.push(JSON.parse(raw));sessions.push(session);}
  },buzz(){}};
  vm.createContext(env);
  for(const [,src,inline] of read('index.html').matchAll(/<script(?: src="([^"]+)")?>([\s\S]*?)<\/script>/g))
    vm.runInContext(src?read(src):inline,env,{filename:src||'inline'});
  await Promise.resolve();
  const page=()=>sheet.children[0];
  const find=label=>page().children.find(b=>b.tagName==='BUTTON'&&b.children[0].textContent===label);
  const press=label=>{const b=find(label);assert(b,label);b.click();};
  const key=key=>env.receive('input',key);
  const android=system==='Android',id=nativeRow?.id||'org.example.game',title='Mount <Air>';
  const uri=nativeRow?.uri||(android?id:'content://my-game');
  const scan=(path=uri)=>env.receive(android?'apps':'roms',JSON.stringify([{id,system,title,uri:path}]),7);
  if(system){env.receive('profile',profile,7);scan();}
  key(android?'l3':'a');key('y');
  assert(find('Launch'));
  if(!system){assert(!find('Game manual'));return;}
  const reply=(req,change={},session=7)=>env.receive('manual',JSON.stringify({
    id,system,ticket:req.ticket,busy:false,message:'',attached:false,...change
  }),session);
  const status=()=>page().querySelector('p').textContent;
  press('Game manual');
  const check=manuals.at(-1);
  assert.deepEqual(check,{id,system,uri,value:'status',ticket:check.ticket});
  assert.equal(typeof check.ticket,'string');
  assert(status().includes(title));
  assert.match(find('Choose PDF').querySelector('small').textContent,/32 MB/);
  const before=status();
  reply(check,{},6);reply(check,{id:'another'});reply(check,{system:'another'});
  assert.equal(status(),before);
  press('Choose PDF');assert.equal(manuals.length,1);
  reply(check);
  assert.match(status(),/private offline copy/);
  press('Remove copy');assert.equal(manuals.length,1);
  press('Choose PDF');
  reply(manuals.at(-1),{message:'Canceled.'});
  assert.match(status(),/Canceled/);
  press('Choose PDF');
  const choose=manuals.at(-1);
  assert.equal(choose.value,'choose');assert.notEqual(choose.ticket,check.ticket);
  env.receive('pause','');
  scan(); // Same identity, replacement row object on return from the picker.
  reply(check,{attached:true});
  reply(choose,{busy:true,message:'Copying…'});
  env.receive('resume','');
  assert.match(status(),/Copying/);
  press('Choose PDF');press('Remove copy');assert.equal(manuals.length,3);
  reply(choose,{attached:true});
  assert.match(status(),/Quick → Game manual/);
  reply(choose); // Duplicate final response cannot undo the first.
  press('Remove copy');assert(find('Keep manual'));
  assert.equal(document.activeElement,find('Keep manual'));
  key('b');assert.equal(manuals.at(-1).value,'status');
  reply(manuals.at(-1),{attached:true});
  press('Remove copy');press('Remove copy');
  assert.equal(manuals.at(-1).value,'remove');
  reply(manuals.at(-1));
  key('b');assert.equal(document.activeElement,find('Game manual'));

  press('Game manual');
  const late=manuals.at(-1);
  key('b');
  if(!android){
    press('Edit metadata title');
    const draft=document.activeElement;
    assert.equal(draft.tagName,'INPUT');
    draft.value='Work in progress';
    reply(late,{attached:true});
    assert.equal(document.activeElement,draft);assert.equal(draft.value,'Work in progress');
    key('b');
  }
  press('Game manual');
  reply(late,{attached:true});
  assert.match(status(),/Checking/);
  reply(manuals.at(-1),{attached:true});
  press('Remove copy');
  const stale=find('Remove copy'),count=manuals.length;
  scan('content://changed');
  stale.click();
  assert.equal(page().firstElementChild.textContent,'Library changed');
  env.receive('profile',profile,8);reply(late);
  assert(sheet.hidden);assert.equal(manuals.length,count);
  assert(sessions.every(value=>value===7));
  assert(!calls.some(command=>['launch','launchPeanut','save'].includes(command)));
}
(async()=>{
  if(process.argv[2]==='--native-rows'){
    for(const row of JSON.parse(process.argv[3]))await exercise(row.system,row);
  }else for(const system of [null,'3DS','Android'])await exercise(system);
  console.log('PASS Game manual setup, picker resume, stale target and profile guards, draft focus and confirmed removal');
})().catch(error=>{console.error(error);process.exitCode=1;});

const fs=require('node:fs'), assert=require('assert/strict'),vm=require('node:vm');
class Element {
  constructor(name){this.name=name;this.children=[];this.dataset={};this.attrs={};this.events={};this.style={setProperty(){}};this.classList={contains:()=>false,toggle(){}};this.hidden=true;this.textContent='';}
  get firstChild(){return this.children[0];}
  get firstElementChild(){return this.firstChild;}
  get lastChild(){return this.children.at(-1);}
  set innerHTML(html){this.content={firstElementChild:new Element('model')};}
  append(...children){for(const child of children){child.parentElement=this;this.children.push(child)}}
  remove(){this.parentElement.children=this.parentElement.children.filter(child=>child!==this);this.parentElement=null}
  replaceChildren(...children){this.children=[];this.append(...children.filter(x=>x instanceof Element))}
  setAttribute(k,v){this.attrs[k]=v}
  toggleAttribute(k,v){this.attrs[k]=!!v}
  removeAttribute(k){delete this.attrs[k]}
  querySelector(s){return get(s)}
  addEventListener(k,f){this.events[k]=f}
}
const elements = new Map();
function get(s){if(!elements.has(s))elements.set(s,new Element(s));return elements.get(s)}
for(const name of ['name','day','charge'])get('parent'+name).append(get(name));
const calls=[];
const document={querySelector:get,getElementById:get,createElement:s=>new Element(s),documentElement:get('html'),addEventListener(){},hidden:false};
const env={console,document,Intl,Date,Promise,clearTimeout,clearInterval,setTimeout,setInterval(){},addEventListener(){},matchMedia:()=>({matches:false}),heroModel:Object.assign(()=>'<span></span>',{serial:()=> 'CG·ABCDEF',relabel(){}}),coverHue:()=>25,Themes:{apply(){},names:[]},updatePower(){},StageBridge:{turn:key=>calls.push(['turn',key]),activate:id=>calls.push(['launch',id])}};
env.window=env;
vm.runInNewContext(fs.readFileSync('app/src/main/assets/stage.js','utf8'),env);
let snapshot={title:'Game',id:'A',system:'Android',spin:true};
const stage=get('.showcase'),mount=get('object'),face=get('.ld-reverse');
env.showHero(snapshot);
const mesh=get('.float-plane').firstChild;
assert.equal(mount.attrs['aria-label'],'Launch Game');
let details={...snapshot,inspectKey:'1',inspectId:'A',rear:false};
env.showHero(details);
assert.equal(mount.attrs['aria-label'],'Turn cartridge for Game');
mount.events.click({detail:0});
assert.deepEqual(calls.pop(),['turn','1']);
env.showHero({...details,rear:true,history:'2 launches · 6m 44s'});
assert.equal(stage.dataset.side,'back');
assert.equal(mount.attrs['aria-label'],'Show cover of Game');
assert.equal(face.lastChild.firstChild.textContent,'Android');
assert.equal(face.lastChild.lastChild.textContent,'2 launches · 6m 44s');
assert.equal(mesh,get('.float-plane').firstChild);
env.showHero(snapshot);
assert.equal(stage.dataset.side,'front');
assert.equal(face.children.length,0);
assert.equal(mount.attrs['aria-label'],'Launch Game');
mount.events.click({detail:1,preventDefault(){}});
assert.equal(calls.length,0);
mount.events.click({detail:0});
assert.deepEqual(calls.pop(),['launch','A']);
console.log('PASS stage labels, turn routing, one mesh, reverse history and dismissal');

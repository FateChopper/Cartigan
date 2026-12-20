// Production tab navigation on a lower display that declines programmatic focus.
const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm');
const source=fs.readFileSync(__dirname+'/../app/src/main/assets/navigation.js','utf8');
const frames=new Map(),listeners={};
let serial=0,reads=0,writes=0;
const window={
  requestAnimationFrame(fn){frames.set(++serial,fn);return serial;},
  cancelAnimationFrame(id){frames.delete(id);},
  addEventListener(type,fn){listeners[type]=fn;},
  removeEventListener(type,fn){if(listeners[type]===fn)delete listeners[type];}
};
function paint(){
  for(const [id,fn] of frames){frames.delete(id);fn();}
}
class Node {
  children=[];dataset={};classList={add(){},remove(){},toggle(){}};
  append(...nodes){this.children.push(...nodes);}
  prepend(node){this.children.unshift(node);}
  setAttribute(){}
  addEventListener(type,fn){this[type]=fn;}
  contains(node){return node===this||this.children.some(c=>c.contains?.(node));}
  blur(){document.activeElement=null;}
}
const document={createElement:()=>new Node(),activeElement:null};
vm.runInNewContext(source,{window,document,Sound:{play(){},unlock(){}}});
function fixture(profile){
  let current=0,scroll=0;
  const rows=['Home','Games','Device','Apps','System'].flatMap(group=>
    [1,2,3,4,5].map(i=>[group+' '+i]));
  const buttons=[...rows,['Back']].map((_,i)=>({
    get offsetTop(){reads++;return 110+(i%5)*50;},offsetHeight:45
  }));
  const headings=['Home','Games','Device','Apps','System'].map((textContent,i)=>
    ({textContent,nextElementSibling:buttons[i*5]}));
  const page=new Node();
  page.clientHeight=250;
  Object.defineProperty(page,'scrollTop',{get(){return scroll;},set(value){scroll=value;writes++;}});
  page.querySelectorAll=()=>headings;
  page.querySelector=q=>q==='button.current'?buttons[current]:new Node();
  window.NavigationTabs({page,rows,buttons,profile,index:0,highlight(i){current=i;}});
  page.children[0].offsetHeight=80;
  return {page,key:k=>page.pad(k,current),selected:()=>rows[current]?.[0]};
}
const profile={}, {page,key,selected}=fixture(profile);
key('r');key('r');key('r');
for(let i=0;i<4;i++)key('down');
assert.equal(selected(),'Apps 5');
key('l');key('r');
assert.equal(selected(),'Apps 5','Remember the controller row without a DOM focus event');
assert.equal(frames.size,1);
paint();
assert.equal(reads,1);
assert.equal(writes,1);
assert.equal(page.scrollTop,110);
key('up');key('up');key('up');
paint();
assert.equal(page.scrollTop,75,'Keep the row below the sticky header');
const find=page.children[0].children[1];
document.activeElement=find;
listeners.resize();
paint();
assert.equal(document.activeElement,find);
key('down');
assert.equal(document.activeElement,null,'Do not route the next A to a stale header button');
assert.equal(key('a'),false);
page.onExit();
assert.equal(frames.size,0);
assert.equal(listeners.resize,undefined);
const reopened=fixture(profile);
reopened.key('left');reopened.key('left');
assert.equal(reopened.selected(),'Apps 2');
reopened.page.onExit();
const other=fixture({});
other.key('left');other.key('left');
assert.equal(other.selected(),'Apps 1','Tab memory belongs to the profile');
other.page.onExit();
console.log('PASS denied DOM focus, Apps row memory, one scroll per frame, header focus and profile isolation');

/* Run real launch, routing and menu guards against a small offline bridge. */
const fs = require('node:fs');
const vm = require('node:vm');
const path = require('node:path');
const assert = require('node:assert/strict');
const assets=path.join(__dirname,'../app/src/main/assets');
const read=name=>fs.readFileSync(path.join(assets,name),'utf8');
const app=read('app.js');
function between(start,end){
  const begin=app.indexOf(start), stop=app.indexOf(end,begin+1);
  assert(begin>=0 && stop>begin,start);
  return app.slice(begin,stop);
}
const ctx={window:{},assert,clearTimeout};
vm.runInNewContext(read('routes.js'),ctx);
const code=[
  between('let peanutBuilds=[];','// Peanuts Home links'),
  between('function peanutId(','function peanutLink('),
  between('function peanutBuildLabel(','function peanutShelf('),
  between('function sameTitleTarget(','function companionEditor('),
  between('async function launch(t,','// Preserve the grid position'),
].join('\n');
vm.runInNewContext(code+`
const Routes=window.Routes;
const pkg='dev.nxnative.android.peanuts',other=pkg+'.plus',key='010074A01BF12000';
const system='Peanuts Native';
const t={id:'g1',system:'Switch',uri:'content://games/x',path:'Switch/Game ['+key+'].nsp'};
const file={id:'p1',system,uri:'content://games/prepared',path:'Peanuts/Base ['+key+'].nup'};
const p={switchPairs:{},peanutLinks:{},players:{Switch:{pkg:'dev.eden.eden_emulator'}},titlePlayers:{},
  folders:{},dual:{},companionTitles:{},companionSystems:{}};
const routes=Routes.create({profile:()=>p,apps:()=>[]}),mapping=routes.resolve;
const document={hidden:false},native=true,folder=0,groups=[{key:'all'}],sheet={children:[]};
const active={id:pkg,peanuts:true},plus={id:other,peanuts:true,peanutRecent:[key]};
let locked=false,paused=false,handoff=false,displayRevision=0,cardTimer,toast='';
const Motion={clear(){}}, Sound={play(){}}, current=()=>t;
const canAnimateLaunch=()=>false,wakeClock=()=>false,save=()=>{},draw=()=>{},details=()=>{},peanutSetup=()=>{};
const log=[],send=(kind,payload)=>log.push({kind,...payload});
function close(){sheet.children=[];}
function say(text){toast=text;}
function menu(title,rows){return sheet.children[0]={title,rows};}
function field(title,value,submit){return sheet.children[0]={title,submit};}
function click(label){
  const row=sheet.children[0].rows.find(([name])=>name===label);
  assert(row,label);
  row[1]();
}
assert.equal(Routes.switchId(t),key);
assert.equal(Routes.switchId(file),key);
for(const path of ['a [010074A01BF12800].nsp','a [010074A01BF13001].xci','a ['+key+'] ['+key+'].nsp','a.nro']){
  assert.equal(Routes.switchId({...t,path}),null);
}
assert.equal(Routes.switchId({...file,path:'Game ['+key+'].nutshell'}),null);
assert.equal(Routes.switchId({...t,path:'['+key+']/untagged.xci'}),'');
peanutFiles.set(key,file);
peanutBuilds=[active,plus];
assert.equal(peanutMatch(key).builds[0].id,other);
switchPeanuts(t);
click('Play via Peanuts Plus');
assert.equal(log.at(-1).kind,'launchPeanut');
assert.equal(log.at(-1).titleId,key);
assert.equal(log.at(-1).pkg,other);
assert.equal(log.at(-1).id,t.id);
assert(!('uri' in log.at(-1)));
assert.equal(log.at(-1).dual,true);
assert.equal(mapping(t).pkg,'dev.eden.eden_emulator');
p.peanutLinks[key]={pkg,name:'Home game'};
assert.equal(peanutMatch(key).builds[0].id,pkg);
switchPeanuts(t);
const previous=log.length;
peanutBuilds=[plus];
click('Play via Peanuts Native');
assert.equal(log.length,previous);
assert.match(toast,/changed/);
assert.equal(peanutMatch(key).builds.length,0);
delete p.peanutLinks[key];
peanutBuilds=[active];
switchPeanuts(t);
click('Play via Peanuts Native');
assert.equal(log.at(-1).uri,file.uri);
assert.equal(log.at(-1).system,system);
assert.equal(log.at(-1).id,t.id);
peanutFiles.set(key,null);
assert.equal(peanutMatch(key).builds.length,0);
t.path='untagged.nsp';
switchPeanuts(t);
click('Pair by title ID');
sheet.children[0].submit(key);
assert(!p.switchPairs[t.id]);
p.peanutLinks[key]={pkg,name:'Home game'};
sheet.children[0].submit(key.toLowerCase());
assert.equal(p.switchPairs[t.id],key);
click('Unpair this game');
assert(!p.switchPairs[t.id]);
click('Use Switch emulator');
assert.equal(log.at(-1).uri,t.uri);
assert.equal(log.at(-1).pkg,'dev.eden.eden_emulator');
`,ctx);
console.log('PASS Switch base IDs, owner priority, stale targets, one-time launch, manual pairing and emulator fallback');

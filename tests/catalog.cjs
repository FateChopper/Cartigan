// Run with node tests/catalog.cjs. No browser or Android APIs required.
'use strict';
const fs = require('node:fs');
const vm = require('node:vm');
const assert = require('node:assert/strict');
const context = {window: {}};
vm.runInNewContext(fs.readFileSync(__dirname+'/../app/src/main/assets/catalog.js','utf8'), context);
const {build,layout,step,options} = context.window.Catalog;
const profile = () => ({collections:{},plays:{},favorites:[],pins:[],recent:[],front:[],rules:[],layout:{},folders:{}});
const group = (catalog,key) => catalog.groups.find(g=>g.key===key);
const ids = list => Array.from(list,t=>t.id);
const keys = catalog => Array.from(catalog.groups,g=>g.key);
const empty = build(profile(),[],[],'');
assert.deepEqual(keys(empty),['all','favorites','recent','media','android']);
assert(empty.groups.every(g=>g.count===(g.key==='media'?5:0) && !g.samples.length && g.view==='grid'));
const roms=[
  {id:'a',title:'Kart 10',system:'GBA',path:'Sports/Racing/Kart 10.gba'},
  {id:'b',title:'Kart 2',system:'3DS',path:'Racing/Kart 2.cci'},
  {id:'c',title:'Alpine',system:'GBA'},
  {id:'d',title:'Zero',system:'GBA'},
];
const apps=[{id:'app',title:'Kart Lab',system:'Android'}];
const p=profile();
p.recent=['app','gone','b','c'];
p.favorites=['gone','app','a'];
p.pins=['a','gone','app'];
p.plays={a:2,c:10,b:3};
p.front=['system:GBA','gone','recent'];
p.collections={'set:one':{name:'Mix',ids:['app','app','b','missing']},'set:bad':{name:'Bad'},'all':{name:'Shadow',ids:[]}};
p.rules=['rACiNG','GBA','Lab'];
p.folders['system:GBA']={label:'Mix',view:'shelf',color:'#fdAc8F'};
p.folders.favorites={label:'     ',color:'red;border:0',sort:'unknown',view:'other'};
const catalog=build(p,roms,apps,'');
assert.deepEqual(keys(catalog).slice(0,2),['system:GBA','recent']);
assert(!keys(catalog).includes('set:bad'));
assert.equal(group(catalog,'all').count,4);
assert.deepEqual(ids(group(catalog,'set:one').titles),['app','b']);
assert.deepEqual(ids(group(catalog,'recent').titles),['app','b','c']);
assert.deepEqual(ids(group(catalog,'favorites').titles),['a','app']);
assert.deepEqual(ids(catalog.pinned),['a','app']);
assert.deepEqual(ids(group(catalog,'rule:rACiNG').titles),['a','b']);
assert.deepEqual(ids(group(catalog,'rule:GBA').titles),['a','c','d']);
assert.deepEqual(ids(group(catalog,'rule:Lab').titles),['app']);
const gba=group(catalog,'system:GBA');
assert(gba.pinned && gba.color==='#fdAc8F' && gba.label==='Mix' && gba.view==='shelf');
const fav=group(catalog,'favorites');
assert(fav.color==='' && fav.view==='grid' && fav.label==='Favorites' && fav.sort==='Original');
const searched=build(p,roms,apps,'kART');
assert.equal(keys(searched)[0],'search');
assert.deepEqual(ids(searched.groups[0].titles),['a','b','app']);
assert.equal(build(p,roms,apps,'no matches').groups[0].count,0);
const expected = new Map([
  ['Original','abcd'],['Title A–Z','cbad'],['Title Z–A','dabc'],
  ['Recently played','bcad'],['Most played','cbad'],['System','bcad']
]);
for(const sort of options){
  p.folders.all={sort};
  const titles=group(build(p,roms,apps,''),'all').titles;
  assert.equal(ids(titles).join(''),expected.get(sort),sort);
  assert.equal(ids(roms).join(''),'abcd','Sort mutated the scanner index');
  for(const cover of ['a','b','c','d']){
    p.folders.all.cover=cover;
    const g=group(build(p,roms,apps,''),'all');
    assert.equal(g.cover,cover);
    assert.equal(ids(g.titles).join(''),expected.get(sort));
    assert.equal(ids(g.samples).join(''),cover+expected.get(sort).replace(cover,'').slice(0,2));
  }
}
// The same ID may be valid on one shelf and absent on another.
const covers=profile();
covers.front=['system:GBA'];covers.pins=['a','app'];
covers.shelfSpecs={'shelf:stars':{name:'My stars',systems:[],favorite:'yes',played:'any',art:'any',text:''}};
covers.favorites=['b','c'];
covers.folders={'system:GBA':{cover:'d'},'system:3DS':{cover:'d'},all:{cover:'app'},
  search:{cover:'c'},'shelf:stars':{cover:'c'},android:{cover:'app'},media:{cover:'a'}};
const byCover=build(covers,roms,apps,'Kart');
function samplesOf(catalog,key,expectedCover,samples){
  const g=group(catalog,key);
  assert.equal(g.cover,expectedCover,key);
  assert.deepEqual(ids(g.samples),samples,key);
}
samplesOf(byCover,'system:GBA','d',['d','a','c']);
assert.equal(group(byCover,'system:GBA').pinned,true);
assert.deepEqual(ids(byCover.pinned),['a','app']);
samplesOf(byCover,'system:3DS','',['b']);
samplesOf(byCover,'all','',['a','b','c']);
samplesOf(byCover,'search','',['a','b','app']);
samplesOf(byCover,'android','app',['app']);
samplesOf(byCover,'media','',[]);
samplesOf(byCover,'shelf:stars','c',['c','b']);
covers.favorites=['b'];
samplesOf(build(covers,roms,apps,''),'shelf:stars','',['b']);
samplesOf(build(covers,roms.slice(0,-1),apps,''),'system:GBA','',['a','c']);
samplesOf(build(JSON.parse(JSON.stringify(covers)),roms,apps,''),'system:GBA','d',['d','a','c']);
for(const cover of ['',null,{},3,['d'],'missing','__proto__','content://private/path','data:image/jpeg;base64,ABC']){
  covers.folders.all={cover};
  samplesOf(build(covers,roms,apps,''),'all','',['a','b','c']);
}
covers.folders.all=Object.create({cover:'d'});
samplesOf(build(covers,roms,apps,''),'all','',['a','b','c']);
const {folderSamples}=context.window.Catalog;
const duplicates=[roms[0],roms[0],roms[1],roms[2],roms[2]];
assert.deepEqual(ids(folderSamples(duplicates,'c').samples),['c','a','b']);
assert.deepEqual(ids(folderSamples(duplicates,'').samples),['a','b','c']);
assert.equal(folderSamples([{id:'content://private/path'}],'content://private/path').cover,'');
assert.equal(folderSamples([{id:'preview-3DS/秋 空.3ds'}],'preview-3DS/秋 空.3ds').cover,'preview-3DS/秋 空.3ds');
console.log('Folder front covers, sort, rescan, pins, shelf membership and invalid selections passed.');
for(const [tv,home,columns] of [[false,true,4],[true,true,3],[false,false,5],[true,false,4]]){
  const grid=layout(p,tv,home);
  assert.equal(grid.cols,columns);assert.equal(grid.size,columns*2);
  for(let cols=3;cols<=6;cols++)for(let rows=1;rows<=5;rows++){
    p.layout[grid.prefix+'Cols']=cols;p.layout[grid.prefix+'Rows']=rows;
    const saved=layout(p,tv,home);
    assert.equal(saved.cols,cols);assert.equal(saved.rows,rows);
    assert.equal(saved.size,cols*rows);
  }
  for(const invalid of [0,6,4.5,'5',null]){
    p.layout[grid.prefix+'Rows']=invalid;
    assert.equal(layout(p,tv,home).rows,2);
  }
  p.layout[grid.prefix+'Cols']=-2;p.layout[grid.prefix+'Rows']='3';
  assert.equal(layout(p,tv,home).size,columns*2);
}
// Defaults follow the physical display. A dock must ignore the paired
// lower-screen marker even while the native display callback is in flight.
context.document={documentElement:{dataset:{screen:'lower'}}};
for(const width of [390,480,1240]){
  context.innerWidth=width;
  for(const home of [false,true]){
    const fresh=profile();
    const grid=layout(fresh,false,home);
    assert.deepEqual([grid.cols,grid.rows,grid.size],[4,3,12]);
    const dock=layout(fresh,true,home);
    assert.deepEqual([dock.cols,dock.rows],[home?3:4,2]);
    fresh.layout[grid.prefix+'Cols']=0;
    fresh.layout[grid.prefix+'Rows']='2';
    assert.equal(layout(fresh,false,home).size,12);
    fresh.layout[grid.prefix+'Rows']=2;
    assert.equal(layout(fresh,false,home).size,8);
    fresh.layout[grid.prefix+'Cols']=3;
    assert.equal(layout(fresh,false,home).size,6);
  }
}
context.document.documentElement.dataset.screen='upper';
assert.equal(layout(profile(),false,true).size,8);
assert.equal(layout(profile(),false,false).size,10);
delete context.document;
delete context.innerWidth;
// Round-trip distinct values together to detect accidental sharing between grids.
const custom=profile();
custom.layout={handFoldersRows:5,handGamesRows:4,tvFoldersRows:3,tvGamesRows:1,
  handFoldersCols:6,handGamesCols:5,tvFoldersCols:4,tvGamesCols:3};
const restored=JSON.parse(JSON.stringify(custom));
for(const [tv,home,size] of [[false,true,30],[false,false,20],[true,true,12],[true,false,3]]){
  assert.equal(layout(restored,tv,home).size,size);
}
const library=Array.from({length:12007},(_,i)=>({id:'g'+i,title:'Stage '+i,system:'Platform '+i%31}));
const big=profile();
big.rules=['platform 20','Stage 12006'];big.folders.all={sort:'Title Z–A'};
const result=build(big,library,apps,'');
assert.equal(group(result,'all').count,library.length);
assert.equal(group(result,'all').titles[0].id,'g12006');
assert.equal(group(result,'rule:Stage 12006').count,1);
assert.equal(result.groups.filter(g=>g.key.startsWith('system:')).length,31);
for(const g of result.groups){
  assert.equal(g.samples.length,Math.min(3,g.titles.length));
  assert.deepEqual(ids(g.samples),ids(g.titles.slice(0,3)));
}
big.folders.all.cover='g0';
const selectedLast=group(build(big,library,apps,''),'all');
assert.deepEqual(ids(selectedLast.samples),['g0','g12006','g12005']);
assert.equal(selectedLast.titles[0].id,'g12006');
assert.equal(selectedLast.titles.length,library.length);
let checks=0;
for(let cols=3;cols<=6;cols++)for(let rows=1;rows<=5;rows++){
  const size=cols*rows;
  // D-pad crosses a full page and lands on the first available item in a sparse final row.
  assert.equal(step(size-cols,size+1,'down',cols,size),size);
  assert.equal(step(size-1,size+1,'down',cols,size),size);
  assert.equal(step(size,size+1,'up',cols,size),size-cols);
  assert.equal(step(size,size+1,'down',cols,size),0);
  for(const n of [0,1,2,cols-1,cols,cols+1,size-1,size,size+1,2*size+1,library.length]){
    for(let i=0;i<Math.max(n,1);i++){
      for(const key of ['left','right','up','down','prev','next']){
        const j=step(i,n,key,cols,size);
        assert(Number.isInteger(j) && j>=0 && j<Math.max(1,n));
        if(key==='left'||key==='right') assert.equal(step(j,n,key==='left'?'right':'left',cols,size),i);
        if(key==='next'||key==='prev'){
          const pages=Math.max(1,Math.ceil(n/size));
          assert.equal(Math.floor(j/size),(Math.floor(i/size)+(key==='next'?1:-1)+pages)%pages);
        }
        checks++;
      }
    }
  }
}
console.log('Catalog, collections, filters, sort, and independent TV/handheld layouts passed;',library.length,'games and',checks,'navigation checks.');

// All rule folders and smart shelves share a single folded path per entry.
{
  const sample=profile();let reads=0;
  sample.rules=['GBA','Adventure','other'];
  sample.shelfSpecs={'shelf:mix':{name:'Mix',systems:[],favorite:'any',played:'any',art:'any',text:'adventure'}};
  const games=Array.from({length:15000},(_,i)=>({id:'m'+i,title:'Title '+i,system:'GBA',
    get path(){reads++;return i%2?'Adventure':'Racing';}}));
  const result=build(sample,games,[],'');
  assert.equal(group(result,'rule:Adventure').count,7500);
  assert.equal(group(result,'shelf:mix').count,7500);
  assert.equal(reads,15000);
  console.log('PASS three rules plus one smart shelf, 15,000 path reads for 15,000 games');
}

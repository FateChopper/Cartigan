const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm');
const base=__dirname+'/../app/src/main/', env={window:{}};
vm.runInNewContext(fs.readFileSync(base+'assets/routes.js','utf8'),env);
let state={players:{},titlePlayers:{}},screen,submit,error,saves=0;
const game={system:'GB',title:'Sample',id:'g1'}, pkg='com.retroarch';
const routes=env.window.Routes.create({
  profile:()=>state,roms:()=>[game],apps:()=>[],native:true,
  menu:(title,rows,back,index)=>screen={title,rows,back,index},
  field:(title,value,fn)=>submit=fn,save:()=>saves++,say:msg=>error=msg,
  request:(system,reply)=>reply({system,packages:[pkg]})
});
function choose(name){
  const i=screen.rows.findIndex(r=>r[0]===name);
  assert(i>=0,screen.title+' missing '+name);
  screen.rows[i][1](i);
}
routes.all(()=>{});
const systems=[...fs.readFileSync(base+'java/dev/thor/home/Emulators.java','utf8').matchAll(/add\("([^"]+)","[^"]*","[^"]*",\s*(?:"([^"]+)"|null)/g)];
assert.equal(systems.length+1,screen.rows.length);
assert.equal(screen.rows[0][0],'Launcher check');
assert.equal(screen.rows[1][0],'Game Boy · 1');
for(const [,system,core] of systems){
  routes.system(system,()=>{});
  choose('RetroArch');
  if(core)assert.equal(screen.rows[0][0],core,system);
  else assert(!screen.rows.some(r=>r[0]==='Use platform core'));
  screen.back();
}
assert.equal(saves,0);
routes.system('GB',()=>{});
choose('RetroArch'); choose('sameboy');
assert.equal(routes.resolve(game).pkg,pkg);
assert.equal(routes.resolve(game).core,'sameboy');
choose('RetroArch');assert.equal(screen.rows[screen.index][0],'sameboy');screen.back();
assert.equal(saves,1);
routes.title(game,()=>{});choose('RetroArch core');choose('Other core');submit('../invalid');
assert(error);assert.equal(saves,1);
submit('gambatte_libretro_android.so');
assert.equal(routes.resolve(game).core,'gambatte');
assert.equal(state.players.GB.core,'sameboy');
choose('Use system default');
assert.equal(routes.resolve(game).core,'sameboy');
assert.equal(saves,3);
console.log('Verified '+systems.length+' launcher entries, core parity, cancel, override, validation and restore.');

// Even with no platform default, a custom component is never saved coreless.
game.system='Switch';
const component='com.retroarch.aarch64/.Player';
const custom=value=>{choose('Custom package or activity');submit(value);};
routes.system('Switch',()=>{});
custom(component);
assert.equal(screen.title,'RetroArch core');
assert.equal(state.players.Switch,undefined);
screen.back();
assert.equal(saves,3);
custom(component);choose('Other core');submit('test_core_libretro_android.so');
assert.equal(state.players.Switch.pkg,component);
assert.equal(state.players.Switch.core,'test_core');
routes.title(game,()=>{});
custom('com.retroarch.ra32');
assert.equal(screen.title,'RetroArch core');
assert.equal(saves,4);
choose('Other core');submit('another_core');
assert.equal(routes.resolve(game).core,'another_core');
assert.equal(routes.resolve(game).pkg,'com.retroarch.ra32');
assert.equal(state.players.Switch.core,'test_core');
custom('com.example.other');
assert.equal(routes.resolve(game).core,'');
assert.equal(saves,6);
routes.boot('3DS',()=>{});
custom(pkg);choose('Other core');submit('example');
assert.equal(saves,6);
choose('Apply');
assert.equal(saves,7);
assert.equal(state.players['3DS'].core,'example');
console.log('Custom RetroArch components and packages require core selection before save.');

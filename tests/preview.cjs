const assert=require('node:assert/strict');
global.window={};
let files, result, notice;
global.document={createElement:()=>({webkitdirectory:false,files,click(){this.onchange()}})};
require('../app/src/main/assets/preview.js');
function choose(...paths) {
  files=paths.map(path=>Object.assign(new Blob(['test'],{type:path.endsWith('.png')?'image/png':'image/jpeg'}),{webkitRelativePath:path}));
  window.Preview.pick(games=>result=games,text=>notice=text);
}
(async()=>{
  choose('ROMs/Peanuts/backup.zip','ROMs/PS2/Peanuts Native/disc.iso',
      'ROMs/Peanuts Native/short.NuTsHeLl','ROMs/peanuts/test.NSP');
  assert.deepEqual(result.map(g=>g.system),['Peanuts Native','Switch']);
  choose('ROMs/Switch/Demo.nup','ROMs/Test.NUTSHELL','ROMs/Switch/Other.nsp');
  assert.deepEqual(result.map(g=>g.system),['Peanuts Native','Peanuts Native','Switch']);
  choose('ROMs/PS2/Hello.iso','ROMs/PS2/hello.jpeg','ROMs/PS2/HELLO.png','ROMs/PS2/.hidden.chd',
      'ROMs/.cache/test.gba','ROMs/file.zip','ROMs/3DS/Title.CCI','ROMs/ThorHomeV2/Test.nsp','ROMs/PSP/sub/Disc.cso');
  assert.deepEqual(result.map(g=>g.system),['PS2','3DS','PSP']);
  const art=result[0].art;
  assert.equal((await fetch(art)).headers.get('content-type'),'image/png');
  assert.equal(result[1].art,'');
  choose('empty/invalid.iso');
  assert.match(notice,/No games/);
  choose('DC/test.CHD');
  assert.equal(result[0].system,'Dreamcast');
  await assert.rejects(fetch(art));
  choose('Games/Genesis/Readme.md','Games/Notes.md','Games/Sega Mega Drive/Title.md',
      'Games/MSX2/Title.dsk','Games/hidden.sna','Games/ZX Spectrum/test.sna',
      'Games/Wii/Channel.wad','Games/Doom/Episode.WAD','Games/other.WAD','Games/PSP/game.wad',
      'Games/PC Engine CD/Disc.chd','Games/ZX Spectrum/C64/name.tap','Games/Atari Jaguar/program.j64',
      'Games/SG-1000/Cart.sg','Games/PC-88/adventure.d88','Games/AMIGA 500/test.lha',
      'Games/Mech.32X','Games/PlayStation 1/Title.cue','Games/3DO/Disc.iso','Games/Adventure.scummvm');
  assert.deepEqual(result.map(g=>g.system),['Genesis','MSX','ZX Spectrum','Wii','Doom','PC Engine CD',
      'C64','Atari Jaguar','SG-1000','PC-88','Amiga','Sega 32X','PS1','3DO','ScummVM']);
  console.log('Preview directory, scoped formats, aliases and object URL tests passed');
})();

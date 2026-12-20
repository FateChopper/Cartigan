// Background, accent, foreground, panel, secondary type, default scene.
(() => {
  'use strict';
  const palettes = {
    'Pearl Mint':['#e8f0f1','#008773','#34494e','#fbfdfd','#50676b','Pearl Plaza'],
    Cosmos:   ['#0a112f', '#63ffe2', '#f6f9ff', '#192345', '#b4c5e9', 'Orbit'],
    Lagoon:   ['#e2f7f8', '#00a99e', '#16465d', '#fafeff', '#507281', 'Archipelago'],
    Sakura:   ['#fce4ee', '#e64c86', '#612040', '#fffafe', '#8b506a', 'Herbarium'],
    Midnight: ['#111634', '#91adff', '#f3f4ff', '#20294d', '#b6c6ef', 'Skyline'],
    Citrus:   ['#f8f6d9', '#e88405', '#49381d', '#fffdf1', '#78613e', 'Afterglow'],
    Graphite: ['#17191c', '#a9e6de', '#f6f9fb', '#292d32', '#bec7cb', 'Alpenglow'],
    Lavender: ['#ebe6ff', '#8056dd', '#3d276b', '#fbfaff', '#6a5a88', 'Skyline'],
    Matcha:   ['#e5efd7', '#579831', '#2b492f', '#fafff4', '#506e51', 'Herbarium'],
    'Neon Reef': ['#071f29', '#37f2bf', '#e1fffd', '#103645', '#9ed3d8', 'Tidepool'],
    'High contrast': ['#000000', '#ffe800', '#ffffff', '#101010', '#ffffff', 'Plain'],
    'Solar Flare': ['#2b101e','#ffb657','#fff6ee','#472035','#e7bdcc','Afterglow'],
    'Glacier': ['#e3f1ff','#3073dd','#183560','#f8fbff','#48668e','Alpenglow'],
    'Borealis': ['#051e2b','#98fdda','#f2fffc','#0a3541','#a5d6db','Aurora'],
    'Ultraviolet': ['#170e32','#fa89fc','#fff3ff','#321b52','#d2beef','Arcade'],
    'Mint Chip': ['#ddf6ea','#188975','#193d3c','#f4fff9','#486e67','Tidepool'],
    'Dusk': ['#291b3d','#ffad88','#fff5eb','#422b53','#eccbe2','Archipelago'],
    'Stardust': ['#f8e9e2','#b2365c','#561b37','#fff8f5','#815065','Orbit'],
    'Laser Blue': ['#031636','#52caff','#e8f7ff','#0c2950','#abcff4','Arcade'],
    'Frutiger Aero':['#b7eeff','#0078be','#062c50','#f0fcff','#366683','Frutiger Aero'],
    'Cloud Parade':['#ffe1c5','#b9386a','#531737','#fff6ef','#854460','Cloud Parade'],
    'Moon Aquarium':['#032445','#57fbe5','#f5ffff','#143759','#aadbe3','Moon Aquarium'],
    'Cloud Harbor':['#e2f7fe','#007984','#164059','#f8fdff','#365e73','Cloud Harbor'],
    'Dusk Harbor':['#26305b','#ffcb86','#fff9f4','#343962','#d3d7f4','Dusk Harbor'],
    'Sakura Local':['#fff1eb','#a83354','#183e58','#fffaf8','#535374','Sakura Local'],
    'Lantern Line':['#18254b','#ffbe58','#fff7ee','#2b345f','#ccd6f8','Lantern Line'],
    'Mint Waves':['#eff9f7','#007f71','#1c413e','#fcffff','#50736e','Mint Waves'],
    'Night Glass':['#101f38','#62f6dc','#f6ffff','#172c47','#bcd4ef','Night Glass'],
    'Opal Tide':['#eafaf4','#006c58','#0a3931','#f8fffc','#40695f','Opal Tide'],
    'Pocket Glass':['#edfffb','#007b70','#103b3a','#fbffff','#416e69','Pocket Glass'],
    'Moonlit Glass':['#0c1536','#c0b8ff','#f8f9ff','#19274a','#cad8fb','Moonlit Glass']
  };
  const names = Object.freeze(Object.keys(palettes));
  const wallpapers = Object.freeze(['Auto','Twilight Lake','Cloud Picnic','Midnight Silk','Orbit','Archipelago','Afterglow','Skyline','Tidepool','Herbarium','Alpenglow','Aurora','Arcade','Plain','Custom','Frutiger Aero','Cloud Parade','Moon Aquarium','Pearl Plaza','Cloud Harbor','Dusk Harbor','Sakura Local','Lantern Line','Mint Waves','Night Glass','Opal Tide','Pocket Glass','Moonlit Glass']);
  const many=(n,draw)=>Array.from({length:n},(_,i)=>draw(i)).join('');
  const dot=(x,y,r,c,alpha=1)=>`<circle cx="${x}" cy="${y}" r="${r}" fill="${c}" opacity="${alpha}"/>`;
  const path=(d,color,alpha=1)=>`<path d="${d}" fill="${color}" opacity="${alpha}"/>`;
  const line=(d,c,w,a=1)=>`<path d="${d}" fill="none" stroke="${c}" stroke-width="${w}" opacity="${a}"/>`;
  const group=(transform,content,alpha=1)=>`<g transform="${transform}" opacity="${alpha}">${content}</g>`;
  // The surfaces use the physical screen size, independent of the swap setting.
  function plaza(w,lower,dark){
    const ink=dark?'#61e4ed':'#58abbe',light=dark?'#baf7ff':'#ffffff';
    const stops=dark?['#102038','#193151','#112940']:['#dcecee','#fbfdfd','#e0f3f1'];
    const gradient=(name,colors)=>'<linearGradient id="'+name+'" x2="0" y2="1">'+colors.map((c,i)=>'<stop offset="'+i/(colors.length-1)+'" stop-color="'+c+'"/>').join('')+'</linearGradient>';
    const defs=gradient('pl-ground',stops)+gradient('pl-glass',dark?['#5eb4c3','#244b70']:['#ffffff','#c0ebf2'])+
      '<radialGradient id="pl-light"><stop stop-color="'+light+'" stop-opacity="'+(dark?.07:1)+'"/><stop offset="1" stop-color="'+light+'" stop-opacity="0"/></radialGradient>'+
      '<pattern id="pl-dots" width="23" height="23" patternUnits="userSpaceOnUse">'+dot(11,13,2.8,light,dark?.14:.95)+dot(11,10.5,2.6,ink,dark?.23:.39)+'</pattern>';
    const clear=lower?'':'<ellipse cx="50%" cy="83%" rx="33%" ry="19%" fill="url(#pl-light)"/>';
    const field=path('M0 0h'+w+'v1080H0Z','url(#pl-ground)')+
      '<ellipse cx="50%" cy="46%" rx="58%" ry="59%" fill="url(#pl-light)"/>'+
      path('M0 0h'+w+'v1080H0Z','url(#pl-dots)',lower?.92:.66);
    const ribbon=(d,c,opacity)=>path(d+' V1200 H-80Z',c,opacity)+line(d,light,5,dark?.2:.9);
    const sea=lower?
      ribbon('M-80 822 C290 1094 794 1080 1320 748','#4ccfc0',.19)+
      ribbon('M-80 919 C560 827 720 1240 1320 931','#72c3ed',.21):
      ribbon('M-80 542 C328 948 827 988 1415 788 S1840 444 2000 486','#65c9ed',.16)+
      ribbon('M-80 760 C500 545 1050 1290 2000 645','#28d4b3',.19)+
      ribbon('M-80 832 C470 1150 1200 741 2000 1010',light,dark?.04:.52);
    const threads=many(7,i=>line(lower?
      'M-20 '+(906+i*17)+' Q660 '+(1280-i*24)+' 1280 '+(808+i*17):
      'M-20 '+(672+i*22)+' C560 '+(1120-i*21)+' 1290 '+(622+i*46)+' 1950 '+(930-i*16),
      light,2.5,dark?.09:.65));
    const tile=(x,y,r,a,s)=>group('translate('+x+' '+y+') rotate('+a+') scale('+r/100+')',
      '<rect x="-50" y="-50" width="100" height="100" rx="22" fill="url(#pl-glass)" stroke="'+ink+'" stroke-width="2"/>'+
      '<rect x="-46" y="-46" width="92" height="92" rx="19" fill="none" stroke="'+light+'" stroke-width="4"/>'+
      path('M-43 -24 Q-43 -43 -24 -43H24 Q43 -43 43 -24V-10 Q-5 -19 -43 17Z',light,.66),s*(dark?.44:1));
    const pieces=lower?[[152,120,61,-16,.45],[225,59,27,13,.55],[1062,916,96,20,.42],[953,988,39,-9,.54]]:
      [[106,531,68,18,.57],[244,349,132,-16,.65],[414,240,44,9,.55],[377,536,62,24,.56],
       [1761,305,74,18,.6],[1583,401,43,-21,.57],[1684,577,149,15,.68],[1498,630,59,-14,.64]];
    return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 '+w+' 1080" preserveAspectRatio="xMidYMid slice"><defs>'+defs+'</defs>'+field+sea+threads+clear+'<g class="live-hover">'+pieces.map(t=>tile(...t)).join('')+'</g></svg>';
  }
  // Cloud Harbor. The floating light station sits over the same inlet that
  // appears on the lower display. Every drawing uses local SVG primitives.
  function harbor(w,lower,dusk,dark){
    const tone=(day,night)=>dusk?night:day;
    const sun=tone('#fffef4','#ffe4a1'), sea=tone('#2fbfc7','#4d54a2');
    const light=tone('#ffffff','#ffc892'), shade=tone('#a7dbf7','#6551a1');
    const ink=tone('#366590','#272953'), red=tone('#ff6556','#db526d');
    const grass=tone('#8bda6b','#55b9a8'),leaf=tone('#29aa89','#39648b');
    const fill=id=>'url(#hb-'+id+')';
    const at=(x,y,s,art,a=1)=>group('translate('+x+' '+y+') scale('+s+')',art,a);
    const gradient=(id,colors)=>'<linearGradient id="hb-'+id+'" x2="0" y2="1">'+
      colors.map((c,i)=>'<stop offset="'+i/(colors.length-1)+'" stop-color="'+c+'"/>').join('')+'</linearGradient>';
    const defs=gradient('sky',tone(['#76cafe','#a9e9ff','#d7f7ff','#fffadf'],['#232756','#504897','#bf76b9','#ffb4a0']))+
      gradient('water',tone(['#c3f5f8','#81e4ec','#57cee0','#71ddce'],['#6c62a6','#464984','#313d73','#202b59']))+
      gradient('puff',tone(['#fff','#fff','#c9ebff'],['#ffd19b','#e492af','#8869b4']))+
      gradient('rock',tone(['#ba8e68','#916fa0','#a98cc8'],['#524e83','#463b69','#665893']))+
      gradient('sail',[light,tone('#ffe2ac','#db8f96')])+
      '<radialGradient id="hb-glow"><stop stop-color="'+sun+'"/><stop offset="1" stop-color="'+sun+'" stop-opacity="0"/></radialGradient>';
    const glint=path('M0 -16Q1 -1 11 0Q1 1 0 16Q-1 1 -11 0Q-1 -1 0 -16',sun);
    const cloud=path('M-144 9Q-143 -20 -100 -20Q-88 -65 -38 -54C-14 -132 92 -111 88 -35Q146 -36 150 3Q191 11 162 19H-131Q-171 18 -144 9',shade)+
      path('M-164 0Q-155 -23 -110 -30Q-102 -73 -43 -65C-17 -151 97 -127 91 -48Q146 -48 154 -8Q188 -6 177 8H-161Z',fill('puff'))+
      path('M-82 -18Q-66 -47 -20 -36Q17 -76 57 -30Q99 -36 112 0H-92Z',sun,.34);
    const balloon=path('M-20 48L-13 74H13L20 48',ink)+path('M-16 67H16L12 87H-12Z','#bc704b')+
      path('M-18 53C-147 -104 147 -104 18 53Z',red)+
      path('M-9 53C-89 -102 89 -102 9 53Z',sun)+path('M-3 53Q-21 -46 0 -65Q21 -46 3 53Z',red)+
      path('M-55 -25Q-42 38 54 -15Q44 22 18 53H-18Q-48 12 -55 -25',ink,.14)+
      dot(-27,-35,9,'white',.54)+line('M-17 53H17',ink,5);
    const fir=path('M-3 0V-29H4V0',ink)+path('M0 -83L-22 -17Q-13 0 22 -17Z',grass)+
      path('M0 -83Q7 -32 -22 -17Q-13 0 22 -17Z',leaf);
    const station=path('M-138 -2L-99 70L-59 85L-39 123L3 117L29 147L60 80L87 71L139 -4Z',fill('rock'))+
      path('M-115 0L-63 69L-87 3L-25 29L-11 107L5 47L29 147L60 80L87 71L139 -4',ink,.26)+
      path('M-145 -6Q-119 -55 -74 -45Q-10 -82 70 -48Q122 -50 148 -2Q111 47 -33 23Q-99 23 -145 -6',leaf)+
      path('M-145 -6Q-119 -55 -74 -45Q-10 -82 70 -48Q122 -50 148 -2Q3 12 -76 6Z',grass)+
      path('M-35 -18Q-63 3 -39 7Q12 19 -45 25L-62 131L-84 18Q-67 17 -75 11Q-105 -10 -35 -18',sea)+
      line('M-58 -12Q-90 -1 -62 8T-71 20L-64 94',sun,5,.83)+
      at(-97,-15,1.1,fir)+at(-73,-24,.78,fir)+at(101,-15,1.36,fir)+at(76,-11,.83,fir)+
      at(6,-13,1,path('M-42 0L-25 -129H25L42 0Q0 13 -42 0',fill('sail'))+
        path('M-34 -60L-29 -97H29L34 -60Q0 -54 -34 -60',red)+path('M0 -128H25L42 0Q29 5 12 5Z',ink,.15)+
        path('M-12 3V-19A12 12 0 0 1 12 -19V3Z',ink)+path('M-35 -124H35V-136H-35Z',ink)+
        path('M-24 -136V-171H24V-136Z',sun)+line('M-24 -171V-136M24 -171V-136',ink,6)+
        path('M-37 -169L0 -203L37 -169',red)+dot(0,-202,6,ink)+
        (dusk?path('M3 -158L365 -262L380 -144L3 -150',sun,.32)+dot(0,-154,65,fill('glow')):''))+
      dot(-119,-14,5,sun)+dot(53,-9,4,sun)+dot(63,-24,4,red);
    const sailboat=path('M-57 0H57L40 21H-34Z',red)+line('M-9 0V-113',ink,4)+
      path('M-4 -105L52 -9H-4ZM-16 -75V-9H-56Z',fill('sail'))+path('M-10 -111V-92L-43 -104Z',red)+
      line('M-70 22H55M-31 32H75',sun,5,.73)+
      line('M-34 39H43M-36 52H24M-22 65H18M-17 82H9',light,7,.37);
    const horizon=lower?180:866;
    let art=path('M0 0H'+w+'V1080H0Z',fill('sky'));
    if(!lower){
      art+=dot(1486,258,330,fill('glow'),dusk?.29:.91)+
        (dusk?path('M1512 171A90 90 0 1 0 1570 290A75 75 0 0 1 1512 171',sun):dot(1486,258,84,sun))+
        many(dusk?63:12,i=>dot(27+(i*733)%1883,86+(i*i*107+i*29)%575,1+i%4,sun,.64))+
        '<g class="tb-cloud">'+at(185,369,.72,cloud,.87)+at(1639,375,.85,cloud)+at(1290,418,.45,cloud,.82)+
        at(463,438,.42,cloud,.72)+at(1894,250,.65,cloud,.86)+'</g>'+
        at(347,258,.93,balloon)+at(496,352,.43,balloon,.86)+
        at(1640,563,.85,line('M-47 5Q-31 -13 -17 4Q-5 -16 10 -11M19 -39Q30 -47 41 -38Q50 -54 61 -49',ink,5,.66));
    }
    art+=at(25,horizon-86,1.76,cloud)+at(w-94,horizon-146,2.15,cloud)+
      at(w-366,horizon-21,1.47,cloud,.87)+at(297,horizon-5,1.25,cloud,.83)+
      path('M0 '+horizon+'H'+w+'V1080H0Z',fill('water'))+
      many(lower?49:19,i=>line('M'+(i*397%w)+' '+(horizon+11+i*97%(1060-horizon))+'h'+(19+i*51%98),sun,3+i%5,.36));
    const reflection=lower?0.86*w:1486;
    art+=many(lower?14:10,i=>{
      const left=reflection-75+((i*29)%98),width=148-9*i;
      return line('M'+left+' '+(horizon+9+i*15)+'h'+width,sun,4+i%3*3,.63-i*.029);
    });
    if(lower){
      art+='<g class="live-hover">'+at(65,344,.89,sailboat)+at(1089,196,.74,sailboat)+at(1162,873,1.19,sailboat)+'</g>';
    }else{
      art+='<g class="tb-float">'+at(229,629,1.14,station)+at(1719,568,1.04,balloon)+'</g>'+
        at(1642,938,.92,sailboat)+at(1730,909,.45,sailboat)+at(386,952,.61,sailboat);
    }
    art+='<g class="tb-twinkle">'+many(21,i=>at((i*263+79)%w,113+(i*151)%946,.5+i%4*.25,glint))+'</g>';
    if(dark!==dusk)art+=path('M0 0H'+w+'V1080H0Z',dark?'#10203e':'#fffcf1',dark?.6:.5);
    return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 '+w+' 1080" preserveAspectRatio="xMidYMid slice"><defs>'+defs+'</defs>'+art+'</svg>';
  }
  // The upper scene follows the shore through a station. On the lower screen
  // the view looks down into the lake from the same flowering trees.
  function railway(w,lower,night,dark){
    const tint=(day,dusk)=>night?dusk:day;
    const navy=tint('#25435d','#1e2250'),red=tint('#eb464b','#bd375c'),cream=tint('#fff8df','#ffc36b');
    const snow=tint('#fffff7','#e1eaff'),pink=tint('#ffa1c2','#f083a9'),petal=tint('#ffedee','#ffbec5');
    const lamp=night?'#ffdb80':'#fff8c9',pine=tint('#25867e','#253767'),mint=tint('#67b99b','#4a558a');
    const grad=(id,colors,radial=false)=>{
      const tag=radial?'radialGradient':'linearGradient';
      return '<'+tag+' id="rail-'+id+'"'+(radial?'':' x2="0" y2="1"')+'>'+
        colors.map((c,i)=>'<stop offset="'+i/(colors.length-1)+'" stop-color="'+c+'"'+(radial&&i===colors.length-1?' stop-opacity="0"':'')+'/>').join('')+'</'+tag+'>';
    };
    const fill=id=>'url(#rail-'+id+')';
    const at=(x,y,s,art,r=0,opacity=1)=>group('translate('+x+' '+y+') rotate('+r+') scale('+s+')',art,opacity);
    const use=(id,x,y,s,r=0)=>'<use href="#rail-'+id+'" transform="translate('+x+' '+y+') rotate('+r+') scale('+s+')"/>';
    const symbol=(id,art)=>'<g id="rail-'+id+'">'+art+'</g>';
    const flower=(c,center)=>many(5,i=>group('rotate('+i*72+')',path('M0 1Q-21 -12 -8 -26L0 -22L6 -26Q23 -16 0 1',c)))+
      dot(0,0,6,center)+dot(-2,-2,3,lamp);
    const defs=grad('sky',tint(['#81d8f6','#b8ecfa','#fff4d6','#ffcfa8'],['#16264f','#404e9e','#b884b0','#ffb588']))+
      grad('lake',tint(['#c4f5ea','#8de2dc','#54c7d1','#51b8c7'],['#8b7fac','#445d97','#2a4682','#212f62']))+
      grad('fuji',tint(['#699bd1','#739fce','#bedddf'],['#434478','#524d89','#9584b1']))+
      grad('sun',tint(['#ff8169','#ffb374'],['#fffcdc','#ffdd94']))+
      grad('lamp',['#ff8753','#ffcd64','#fff2a4','#ffa143'])+grad('glow',[lamp,lamp],true)+
      symbol('bloom',flower(petal,pink))+symbol('bud',flower(pink,red))+
      symbol('twig',path('M0 0Q40 -37 59 -16Q48 14 0 0',mint)+use('bud',26,-4,.72)+use('bloom',-12,11,1.08,15)+use('bloom',18,26,.48,-18))+
      symbol('lantern',line('M0 -88V-41M0 42V76',navy,4)+dot(0,0,110,fill('glow'),.57)+
        path('M-23 -43H23Q56 -4 23 44H-23Q-56 -4 -23 -43',fill('lamp'))+
        many(6,i=>line('M-33 '+(i*12-30)+'q33 9 66 0',red,2,.34))+path('M-23 -48H23V-37H-23ZM-23 42H23V51H-23Z',navy)+
        path('M-4 64H4L8 89H-8Z',red))+
      symbol('fir',path('M0 -80L-24 -9L-14 -14L-26 0H26L16 -14L25 -10Z',pine)+path('M0 -80L-24 -9L-8 -19L-24 0H-5Z',mint))+
      symbol('petal',path('M0 0Q-5 -22 15 -25L16 -19L22 -21Q26 -6 0 0',petal))+
      symbol('glint',path('M0 -17Q2 -2 12 0Q2 2 0 17Q-2 2 -12 0Q-2 -2 0 -17',lamp));
    const branch=path('M-50 -100Q82 -17 245 -8L376 -40L272 1L417 42L233 9Q109 13 -40 -54Z',navy)+
      line('M86 -33Q139 65 215 99M166 70L250 70L302 35M295 24L389 -5L465 -51M41 -50L74 145L111 173',navy,8)+
      many(20,i=>use(i%4===0?'bud':'twig',[28,73,128,158,194,239,282,341,390,435][i%10],[-65,-32,-29,-8,-19,-9,-14,16,17,-19,33,93,142,67,109,67,36,19,-11,-19][i],1.75-i%5*.24,(i*79)%350))+
      (night?use('lantern',113,125,1.16)+use('lantern',308,93,.75):'');
    const cabin=path('M0 -151Q0 -167 12 -167H239Q264 -167 264 -143V-31H0Z',red)+
      path('M0 -134H264V-66H0ZM0 -48H264V-41H0Z',cream)+
      path('M4 -154Q4 -173 23 -173H238Q256 -173 260 -154ZM0 -35H264V-15H0Z',navy)+
      many(5,i=>at(11+i*49,-128,1,path('M0 0H42V54H0Z',navy)+path('M4 4H38V47H4Z',night?'#fff3ae':'#67acbf')+
        path('M5 4H34L4 36Z',snow,.38)+line('M21 4V48',navy,3)))+
      dot(44,-14,15,navy)+dot(208,-14,15,navy)+line('M56 -136V-38M105 -136V-38',navy,3,.6);
    const train=at(-105,0,1,cabin)+at(170,0,1,cabin)+
      path('M422 -161L480 -175Q502 -174 508 -139L522 -40L429 -23Z',red)+path('M428 -145L489 -156L502 -96L432 -85Z',navy)+
      path('M433 -140L484 -150L448 -94L436 -92Z',snow,.29)+path('M433 -74L511 -85L515 -55L436 -42Z',cream)+
      dot(451,-59,10,lamp)+dot(499,-66,10,lamp)+path('M428 -25L521 -42V-19L428 -3Z',navy)+
      line('M253 -174L293 -203L248 -230H277M219 -230H299',navy,6)+
      (night?dot(480,-63,98,fill('glow'),.54)+path('M498 -71L715 -92V-12L498 -61Z',lamp,.17):'');
    const gate=path('M-68 0L-59 -151H-41L-48 0ZM68 0L59 -151H41L48 0ZM-88 -103H88V-117H-88ZM-10 -115H10V-148H-10Z',red)+
      path('M-105 -161Q0 -139 105 -161L91 -139Q0 -123 -91 -139Z',red)+path('M-113 -173Q0 -148 113 -173L106 -158Q0 -136 -106 -158Z',navy)+
      line('M-99 0H96M-41 13H95M-97 24H26',lamp,6,.68);
    const seam=lower?134:733;
    let art=path('M0 0H'+w+'V1080H0Z',fill('sky'))+dot(1654,308,349,fill('glow'),.6);
    if(!lower){
      art+=dot(1660,298,122,fill('sun'))+
        (night?many(46,i=>dot((i*733)%1890,87+(i*i*87+i*31)%461,1+i%4,lamp,.83)):'')+
        path('M749 709Q1135 577 1381 290L1456 286Q1646 518 1973 634V785H737Z',fill('fuji'))+
        path('M1456 286Q1646 518 1973 634V718L1665 584L1473 410L1577 553L1433 399L1409 484L1414 358Z',night?'#a379a4':'#b6c8e7')+
        path('M1183 481Q1290 397 1381 290L1456 286Q1537 385 1655 475L1550 423L1574 470L1465 372L1479 416L1418 358L1357 444L1364 390L1264 483L1303 420Z',snow)+
        path('M1456 286L1413 354L1479 416L1465 372L1574 470L1550 423L1655 475Q1537 385 1456 286Z',petal,.82)+
        path('M1360 523H1882L1725 537H1466ZM1400 562H1650L1446 576Z',snow,.48);
    }
    art+=at(0,seam,1,path('M0 -98L132 -163L244 -95L385 -138L639 -25L767 -72L928 -29L1237 -111L1364 -43L1594 -130L1666 -100L1811 -184L1940 -148V48H0Z',mint)+
      path('M0 -119Q195 -87 413 -56L655 10L1000 -11L1294 -58L1516 -30L1729 -108L1940 -176V42H0Z',pine))+
      many(19,i=>use('fir',i*22-3,seam-34-i%5*3,1.12-i%5*.13))+
      path('M0 '+seam+'H'+w+'V1080H0Z',fill('lake'))+
      many(lower?43:21,i=>line('M'+(i*377%w)+' '+(seam+13+i*67%(1060-seam))+'h'+(12+i*51%92),snow,4+i%4,.26))+
      many(lower?24:15,i=>line('M'+((lower?970:1660)-111+i*53%126)+' '+(seam+14+i*(lower?32:20))+'h'+(184-i*5),lamp,4+i%5,.54));
    if(lower){
      art+=at(568,171,.72,gate)+at(39,7,.80,branch,8)+group('translate(1240 0) scale(-1 1)',at(22,3,.93,branch,8))+
        use('twig',26,954,2.5,44)+use('twig',103,1045,1.86,61)+use('bloom',1145,1059,2.45,20)+use('twig',1200,949,2,100);
    }else{
      art+=at(1696,850,1.07,gate)+
        line('M708 749L719 412M679 468H759M689 444H752',navy,6)+
        many(4,i=>use('fir',582+i*37,766-6*i,1.01+i*.16))+
        at(0,856,1,path('M-12 0H601L612 30H-12Z',navy)+line('M78 22V312M362 22V312M57 26L358 192L598 26',navy,26)+
          line('M-10 28H606',red,12),-5)+
        path('M529 798Q584 712 779 739Q748 799 603 858L509 856Z',pine)+
        line('M-56 462Q228 667 730 466M-56 406Q184 582 730 444',navy,4,.82)+
        line('M76 852L66 404M22 454L120 445M45 427L89 424',navy,11)+
        '<g class="tb-cloud tb-train">'+at(0,856,1,train,-5)+'</g>'+
        at(-20,92,1.22,branch,9)+group('translate(1930 106) scale(-1 1)',at(0,0,.69,branch,-18))+
        use('twig',14,1018,2.55,9)+use('twig',134,1052,2,35)+use('twig',1870,1038,2.78,-45)+use('twig',1768,1081,1.89,55);
    }
    art+='<g class="tb-float">'+many(18,i=>use('petal',(i*337+53)%w,117+(i*117)%926,.5+i%6*.13,i*81))+'</g>'+
      '<g class="tb-twinkle">'+many(14,i=>use('glint',(i*369+99)%w,126+(i*131)%891,.51+i%4*.21))+'</g>';
    if(dark!==night)art+=path('M0 0H'+w+'V1080H0Z',dark?'#10203e':'#fffcf1',dark?.6:.5);
    return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 '+w+' 1080" preserveAspectRatio="xMidYMid slice"><defs>'+defs+'</defs>'+art+'</svg>';
  }
  // Each edition is drawn on two different canvases. The seam joins sky to water,
  // parade balloons to meadows, or the crescent to its reflected ripples.
  // Opal Tide. Keep the center clear for navigation and the upper caption.
  // Each folded sail, compass and pearl has an independent motion clock.
  function opalTide(lower){
    const w=lower?1240:1920;
    const defs=`<defs>
      <linearGradient id="ot-sky" x2="0" y2="1">
        <stop stop-color="#e8faf4"/><stop offset=".32" stop-color="white"/>
        <stop offset=".63" stop-color="#f6fffb"/><stop offset="1" stop-color="#d1f6ec"/>
      </linearGradient>
      <linearGradient id="ot-glass" x2=".8" y2="1">
        <stop stop-color="white"/><stop offset=".48" stop-color="#baf7e5"/>
        <stop offset=".51" stop-color="#8de2cb"/><stop offset="1" stop-color="#47bea4"/>
      </linearGradient>
      <linearGradient id="ot-wave" x2="1" y2=".1">
        <stop stop-color="#60d5bc"/><stop offset=".49" stop-color="#b8f7e6"/><stop offset="1" stop-color="#59c9ae"/>
      </linearGradient>
      <radialGradient id="ot-drop" cx=".32" cy=".24" r=".8">
        <stop stop-color="white"/><stop offset=".36" stop-color="#e7fff7"/>
        <stop offset=".83" stop-color="#8de2cb"/><stop offset="1" stop-color="#e2fff6"/>
      </radialGradient>
      <pattern id="ot-sand" width="30" height="30" patternUnits="userSpaceOnUse">
        <circle cx="12" cy="12" r="1.8" fill="#70cbb5"/>
      </pattern>
      <g id="ot-sail" stroke-linejoin="round" stroke-linecap="round">
        <path d="M-91 32H88L53 73H-55Z" fill="url(#ot-glass)" stroke="#84d6c0" stroke-width="3"/>
        <path d="M-90 32L-11 54L53 73H-55Z" fill="#51bfa9"/>
        <path d="M-8-103Q-20-27-78 20H-8Z" fill="url(#ot-glass)" stroke="#92dac9" stroke-width="3"/>
        <path d="M4-81L73 20H4Z" fill="#baf6e4" stroke="#87d6c4" stroke-width="3"/>
        <path d="M4-81L73 20H40Z" fill="#6bceb5"/>
        <path d="M-8-101V20L-76 20M6-71L6 19H69M-83 36L-12 55 80 36" fill="none" stroke="white" stroke-width="4"/>
        <path d="M4-108L44-99 4-89Z" fill="#44bea1"/>
      </g>
      <g id="ot-compass">
        <circle r="66" fill="url(#ot-drop)" stroke="#91dcca" stroke-width="4"/>
        <circle r="59" fill="none" stroke="white" stroke-width="3"/>
        <path d="M0-50L13-13L50 0L13 13L0 50L-13 13L-50 0L-13-13Z" fill="white" stroke="#91dcca" stroke-width="2"/>
        <path d="M0-50L13-13L0 0L-13 13L-50 0L0 0L0 50L13 13L0 0L50 0L13-13Z" fill="#60cbb1"/>
        <circle r="7" fill="white"/>
      </g>
      <g id="ot-pearl"><circle r="33" fill="url(#ot-drop)" stroke="#a5e6d7" stroke-width="2"/>
        <ellipse cx="-11" cy="-14" rx="10" ry="6" fill="white" transform="rotate(-30 -11 -14)"/>
      </g>
      <path id="ot-star" d="M0-33Q5-5 28 0Q5 5 0 33Q-5 5-28 0Q-5-5 0-33Z" fill="url(#ot-glass)" stroke="#7ed4c0" stroke-width="2"/>
    </defs>`;
    const wake=(d,color,alpha)=>path(d,color,alpha)+line(d,'white',4,.94);
    const tide=lower?
      wake('M-55 82C338 250 811-58 1295 116V-50H-55Z','url(#ot-wave)',.32)+
      wake('M-55 815C307 1080 840 708 1295 914V1160H-55Z','url(#ot-wave)',.55)+
      wake('M-55 966C395 739 748 1160 1295 850V1160H-55Z','white',.51):
      wake('M-60 541C493 733 1390 312 1980 525V1120H-60Z','url(#ot-wave)',.26)+
      wake('M-60 494C622 394 1149 864 1980 531V1120H-60Z','url(#ot-wave)',.55)+
      wake('M-60 559C483 920 1502 432 1980 626V1120H-60Z','white',.64)+
      wake('M-60 693C678 397 1218 1002 1980 657V1120H-60Z','white',.65);
    const icons=lower?
      [['sail',105,720,.78,-7],['compass',1136,287,1,-16],['pearl',98,270,.8,0],
       ['star',309,962,1.1,9],['star',938,92,.82,-7],['pearl',1146,797,1.1,0]]:
      [['sail',262,398,1.23,-6],['compass',1656,352,1.33,19],['star',125,232,.79,10],
       ['star',457,326,.87,-11],['star',1444,230,.93,-3],['sail',1485,535,.52,5],
       ['pearl',129,635,1.32,0],['pearl',409,678,.65,0],['pearl',1789,617,1.18,0]];
    const fleet=icons.map(([id,x,y,s,angle])=>group('translate('+x+' '+y+')',
      WallArt.float('<use href="#ot-'+id+'" transform="rotate('+angle+')"/>',x,y,s),lower?.78:.94)).join('');
    const glints=many(22,i=>dot(30+i*719%(w-60),lower?865+(i*31)%145:532+(i*61)%177,3+i%5,'white',.82));
    return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 '+w+' 1080" preserveAspectRatio="xMidYMid slice">'+
      defs+'<rect width="100%" height="100%" fill="url(#ot-sky)"/>'+
      '<rect width="100%" height="100%" fill="url(#ot-sand)" opacity=".26"/>'+
      '<g class="live-ribbon">'+tide+'</g><g class="live-scene"><g class="live-glint">'+glints+'</g></g>'+fleet+'</svg>';
  }

  // Pocket Glass and Moonlit Glass. Raised shells sit on independent motion anchors.
  // Keep the large pieces beside the folder and outside the lower grid.
  function pocketGlass(lower,night){
    const w=lower?1240:1920;
    const sky=night?['#080f2e','#16285a','#1e3164','#091532']:['#e4fff9','#fff','#effffb','#f9ffff'];
    const glass=night?['#667dd7','#414fa5','#22397d','#3550a1']:['white','#d2fff6','#81efd5','#b1faeb'];
    const surf=night?['#4e65df','#7756e5','#5753de','#519be1']:['#32d7bb','#aeffee','#d0fff8','#32c9c6'];
    const screen=night?['#080f2e','#132450','#22478f']:['#179f91','#47cebc','#87ebd6'];
    const rim=night?'#91bdff':'white',frame=night?'#6b87f3':'#68d8c4';
    const edge=night?'#384d97':'#31af9f',buttons=night?'#bddcff':'#129888';
    const symbol=night?
      '<path d="M8-42A32 32 0 1 0 31-1A27 27 0 0 1 8-42Z" fill="#e1deff"/>'+
      '<path d="M21-39L24-30 32-27 24-24 21-15 18-24 10-27 18-30Z" fill="white"/>':
      '<path d="M0 17L-29-8C-51-32-16-50 0-28C16-50 51-32 29-8Z" fill="#f6ffff"/>';
    const defs=`<defs>
      <linearGradient id="pg-sky" x2="0" y2="1">
        <stop stop-color="${sky[0]}"/><stop offset=".32" stop-color="${sky[1]}"/>
        <stop offset=".78" stop-color="${sky[2]}"/><stop offset="1" stop-color="${sky[3]}"/>
      </linearGradient>
      <linearGradient id="pg-glass" x2=".3" y2="1">
        <stop stop-color="${glass[0]}"/><stop offset=".35" stop-color="${glass[1]}"/>
        <stop offset=".69" stop-color="${glass[2]}"/><stop offset="1" stop-color="${glass[3]}"/>
      </linearGradient>
      <linearGradient id="pg-inset" x2=".4" y2="1">
        <stop stop-color="${screen[0]}"/><stop offset=".5" stop-color="${screen[1]}"/>
        <stop offset="1" stop-color="${screen[2]}"/>
      </linearGradient>
      <linearGradient id="pg-surf" x2="1" y2=".18">
        <stop stop-color="${surf[0]}"/><stop offset=".4" stop-color="${surf[1]}"/>
        <stop offset=".6" stop-color="${surf[2]}"/><stop offset="1" stop-color="${surf[3]}"/>
      </linearGradient>
      <pattern id="pg-mesh" width="36" height="36" patternUnits="userSpaceOnUse">
        <rect x="3" y="3" width="6" height="6" rx="2" fill="#44b7ae" opacity=".12"/>
        <path d="M3 8H9" stroke="${rim}" stroke-width="2"/>
      </pattern>
      <g id="pg-console" stroke-linejoin="round" stroke-linecap="round">
        <rect x="-96" y="-84" width="192" height="187" rx="26" fill="${edge}"/>
        <rect x="-96" y="-93" width="192" height="188" rx="25" fill="url(#pg-glass)" stroke="${frame}" stroke-width="4"/>
        <rect x="-91" y="-88" width="182" height="178" rx="20" fill="none" stroke="${rim}" stroke-width="4"/>
        <rect x="-74" y="-76" width="148" height="74" rx="11" fill="url(#pg-inset)" stroke="${rim}" stroke-width="4"/>
        <path d="M-70-42V-65Q-70-72-62-72H60Q-10-61-70-22Z" fill="${rim}" opacity=".32"/>
        <path d="M-94 7H94" stroke="${edge}" stroke-width="6"/>
        <path d="M-75 7H-52M52 7H75" stroke="${rim}" stroke-width="7"/>
        <rect x="-38" y="22" width="76" height="55" rx="8" fill="url(#pg-inset)" stroke="${rim}" stroke-width="4"/>
        <path d="M-62 36V61M-74 48H-50" stroke="${buttons}" stroke-width="9"/>
        <circle cx="59" cy="56" r="8" fill="${buttons}"/><circle cx="75" cy="39" r="8" fill="${buttons}"/>
      </g>
      <path id="pg-case" d="M-68-86H48L82-52V68Q82 85 65 85H-65Q-82 85-82 68V-71Q-82-86-68-86Z"/>
      <g id="pg-cart" stroke-linejoin="round">
        <use href="#pg-case" y="9" fill="${edge}"/>
        <use href="#pg-case" fill="url(#pg-glass)" stroke="${frame}" stroke-width="4"/>
        <use href="#pg-case" fill="none" stroke="${rim}" stroke-width="4" transform="scale(.94)"/>
        <rect x="-59" y="-58" width="118" height="95" rx="14" fill="url(#pg-inset)" stroke="${rim}" stroke-width="4"/>
        ${symbol}
        <path d="M-55-14V-44Q-55-54-45-54H49L-55 9Z" fill="#fff" opacity=".28"/>
        <path d="M-49 52H49M-49 65H49" stroke="${edge}" stroke-linecap="round" stroke-width="6"/>
      </g>
      <g id="pg-pad" stroke-linejoin="round">
        <path d="M-16-48H16V-16H48V16H16V48H-16V16H-48V-16H-16Z" fill="url(#pg-glass)" stroke="${frame}" stroke-width="5"/>
        <path d="M-43 9V-11H-11V-43H10M20-11H42M-11 22V40" stroke="${rim}" fill="none" stroke-width="5"/>
      </g>
      <g id="pg-key">
        <circle cy="4" r="34" fill="${edge}"/>
        <circle r="34" fill="url(#pg-glass)" stroke="${frame}" stroke-width="3"/>
        <circle r="29" fill="none" stroke="${rim}" stroke-width="4"/>
        <path d="M-12-9L0 3 12-9M0 3V15" stroke="${buttons}" stroke-linecap="round" fill="none" stroke-width="7"/>
      </g>
      <path id="pg-glint" d="M0-29Q3-3 23 0Q3 3 0 29Q-3 3-23 0Q-3-3 0-29Z" fill="${night?'#c0b7ff':'#3fd8bd'}"/>
    </defs>`;
    const arc=(start,a,b,c,d,end)=>`M-130 ${start}C${a} ${b} ${c} ${d} ${w+130} ${end}`;
    const band=(edge,opacity)=>path(edge+'V1150H-130Z','url(#pg-surf)',opacity)+line(edge,night?'#9ca8ff':'white',5,night?.49:.95);
    const waves=lower?
      band(arc(732,276,1122,920,696,998),.4)+band(arc(963,421,762,791,1120,832),.46):
      band(arc(368,510,931,1370,234,585),.43)+band(arc(631,570,230,1302,1040,410),.47);
    const wash=lower?arc(835,542,1130,771,728,982):arc(487,452,1010,1345,314,709);
    const threads=many(6,i=>line(lower?
      arc(794+i*24,443,1120-i*28,900,677+i*33,925-i*10):
      arc(471+i*26,570,972-i*37,1340,334+i*48,748-i*45),night?'#85d6ff':'white',3,night?.54:.85));
    const pieces=lower?
      [['console',72,735,.58,-11],['pad',65,271,1.05,13],['cart',1166,276,.64,12],
       ['key',1170,748,1.35,8],['glint',390,1012,1.15,3],['glint',1014,92,1.15,-8]]:
      [['console',262,384,1.31,-11],['key',112,668,1.08,14],['cart',1640,384,1.35,10],
       ['pad',426,672,.83,12],['pad',1794,640,1.13,-8],['key',1458,194,.8,-14],
       ['glint',122,189,1,6],['glint',442,271,.7,-7],['glint',1480,646,1,9],['glint',1789,173,.84,-11]];
    // Scale the lower drift too, keeping both shells inside the narrow gutters.
    const drift=lower?' scale(.7)':'';
    const icons=pieces.map(([id,x,y,scale,angle])=>group(`translate(${x} ${y})`+drift,
      WallArt.float(`<use href="#pg-${id}" transform="rotate(${angle})"/>`,x,y,scale),lower?.76:.95)).join('');
    // Keep the faint stars stationary behind the falling light.
    const stars=night?many(lower?62:108,i=>dot((i*373+17)%w,(i*i*7+i*43+53)%1080,1+i%3,
      i%2?'#a7c4ff':'#fff',.25+(i%5)*.12)):'<rect width="100%" height="100%" fill="url(#pg-mesh)"/>';
    const trails=night&&!lower?
      path('M28 365L340 184L36 373Z','#7a93e6',.48)+dot(36,369,4,'#b6deff')+
      path('M1533 670L1912 469L1540 677Z','#8baaff',.55)+dot(1538,674,4,'#b6deff'):'';
    const glints=many(18,i=>dot(36+i*349%(w-72),(lower?920:565)+(i*67)%124-62,3+i%6,'white',.9));
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} 1080" preserveAspectRatio="xMidYMid slice">
      ${defs}<rect width="100%" height="100%" fill="url(#pg-sky)"/>
      ${stars}
      <g transform="translate(0 ${night&&lower?80:0})">
        <g class="live-ribbon">${waves}${path(wash+'V1150H-130Z',night?'#0c163c':'white',.76)}</g>
        <g class="live-scene"><g class="live-current">${threads}</g><g class="live-glint">${trails}${glints}</g></g>
      </g>
      ${icons}</svg>`;
  }

  function scene(which,dark,lower=document.documentElement.dataset.screen==='lower'){
    if(which==='Pocket Glass'||which==='Moonlit Glass')return pocketGlass(lower,which==='Moonlit Glass');
    if(which==='Opal Tide')return opalTide(lower);
    if(which==='Mint Waves'||which==='Night Glass')return window.WallArt.draw(lower,which==='Night Glass');
    if(which==='Plain')return '';
    const w=lower?1240:1920;
    if(which==='Sakura Local'||which==='Lantern Line')return railway(w,lower,which==='Lantern Line',dark);
    if(which==='Cloud Harbor'||which==='Dusk Harbor')return harbor(w,lower,which==='Dusk Harbor',dark);
    if(which==='Pearl Plaza')return plaza(w,lower,dark);
    const artwork={
      Orbit:'Cosmos',Skyline:'Midnight',Tidepool:'Neon Reef',Herbarium:'Matcha',
      Alpenglow:'Glacier',Aurora:'Borealis',Arcade:'Ultraviolet',
      'Frutiger Aero':'Frutiger Aero','Moon Aquarium':'Moon Aquarium'
    }[which];
    if(artwork)return edition(artwork,dark,lower);
    const family=['Twilight Lake','Cloud Picnic','Midnight Silk'].includes(which)?which:
      ['Archipelago','Cloud Parade','Herbarium','Frutiger Aero','Tidepool'].includes(which)?'Cloud Picnic':
      ['Orbit','Skyline','Aurora','Moon Aquarium','Arcade'].includes(which)?'Midnight Silk':'Twilight Lake';
    const twilight=family==='Twilight Lake',playful=family==='Cloud Picnic';
    const night=!twilight&&!playful;
    const hue=which===family?0:(wallpapers.indexOf(which)*19)%96-40;
    const palette=twilight?['#48396e','#9969a4','#ffae91','#ffe7b7','#a26890','#665985','#373a66','#192c50']:
      playful?['#74d6ed','#c7f3f1','#ffedc4','#fff6e5','#96ddbe','#63c4ae','#4396a1','#377482']:
      ['#09101e','#122139','#1f334b','#b9d8ff','#293e56','#233952','#132842','#10192c'];
    const [top,mid,base,shine,far,ridge,near,deep]=palette;
    const grad=(id,colors)=>'<linearGradient id="'+id+'" x2="0" y2="1">'+colors.map((c,i)=>'<stop offset="'+i/(colors.length-1)+'" stop-color="'+c+'"/>').join('')+'</linearGradient>';
    const defs=grad('tb-day',lower?[base,far,ridge,deep]:[top,mid,base])+grad('sail',['#ffb568','#fa696c'])+
      '<radialGradient id="veil"><stop stop-color="'+shine+'" stop-opacity=".65"/><stop offset="1" stop-color="'+shine+'" stop-opacity="0"/></radialGradient>';
    const hills=(c,y,flip=false)=>group('translate(0 '+y+')'+(flip?' translate('+w+' 0) scale(-1 1)':''),
      path('M0 -145 Q190 -96 '+w*.28+' 0 T'+w*.76+' 14 Q'+w*.88+' 24 '+w+' -65V1200H0Z',c));
    const trees=(right,y,c,n)=>many(n,i=>{
      const h=54+(i*37%117),x=right?w-i*35:i*35;
      return group('translate('+x+' '+(y+i*8)+') scale('+h/120+')',path('M0 -120L-25 -48H-15L-39 -5H-6V30H6V-5H39L15 -48H25Z',c));
    });
    const stars=many(65,i=>{
      const x=(i*617+83)%w,y=(i*317+91)%790;
      return dot(x,y,i%5?1.8:3.2,shine,x>w*.23&&x<w*.77?.2:.7);
    });
    const cloud=(x,y,z)=>group('translate('+x+' '+y+') scale('+z+')',path('M0 0a48 48 0 0 1 60 -40a77 77 0 0 1 151 -5a53 53 0 0 1 68 45Z','#fffdf4',.85));
    const balloon=(x,y,z)=>group('translate('+x+' '+y+') scale('+z+')',
      line('M-25 70L-13 115M25 70L13 115','#83586d',3)+path('M-17 109h34l-4 20h-26Z','#bc7456')+
      path('M-13 89C-37 53 -91 6 -61 -50C-35 -104 35 -104 61 -50C91 6 37 53 13 89Z','url(#sail)')+
      path('M-7 89C-29 14 -34 -70 0 -88C34 -70 29 14 7 89Z','#fff2bd'));
    let art='<rect width="100%" height="100%" fill="url(#tb-day)"/>';
    if(playful){
      if(!lower){
        art+=dot(w-335,270,260,'url(#veil)')+dot(w-335,270,106,shine)+cloud(-100,296,1.6)+cloud(w-425,366,1.25)+
          cloud(223,714,.87)+cloud(w-225,640,1.05)+'<g class="live-hover">'+balloon(163,433,1.2)+balloon(w-143,782,.64)+'</g>'+hills(far,1070)+hills(ridge,1125,true);
      }else{
        art+=hills(far,60)+hills(ridge,133,true)+hills(near,1005)+hills(deep,1090,true);
        for(const side of [0,1])art+=many(13,i=>{
          const x=side?w-i*26:i*26,y=1040-(i*39%65)+i*3;
          return group('translate('+x+' '+y+')',many(5,k=>group('rotate('+72*k+')',dot(0,-12,8,i%2?'#ffb99b':'#fffbea')))+dot(0,0,7,'#ffd46c'));
        });
      }
    }else if(twilight){
      if(!lower){
        art+=stars+dot(w-304,649,402,'url(#veil)')+dot(w-304,649,107,shine);
        art+=path('M0 450L145 614L255 567L463 808L718 851L918 930L1207 803L1399 828L1730 680L1920 716V1080H0Z',far)+
          hills(ridge,924,true)+hills(near,1006)+trees(false,856,deep,13)+trees(true,902,deep,10)+hills(deep,1068);
      }else{
        art+=hills(near,67,true)+hills(deep,120)+path('M0 131H1240V1090H0Z','url(#tb-day)');
        art+=many(57,i=>line('M'+(w*.82+Math.sin(i*5)*62-i*1.6)+' '+(144+15*i)+'h'+(22+Math.sin(i*3)*16+i*1.2),shine,4,.43-i*.006));
        art+=hills(near,1080,true)+trees(false,996,deep,8)+trees(true,1005,deep,9)+hills(deep,1110);
      }
    }else{
      if(!lower){
        art+=stars+dot(283,306,294,'url(#veil)',.25)+path('M307 201a100 100 0 1 0 68 159a89 89 0 0 1 -68 -159Z',shine);
        art+=many(10,i=>line('M-65 '+(700+i*27)+' Q430 1200 1370 893 T2100 486',shine,2,.11));
      }else art+=many(24,i=>line('M-40 '+(i*49)+' Q310 '+(220+i*47)+' 780 '+(128+i*48)+' T1380 '+(i*42),shine,1.8,.09))+dot(1080,0,320,'url(#veil)',.16);
    }
    return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 '+w+' 1080" preserveAspectRatio="xMidYMid slice"><defs>'+defs+'</defs><g style="filter:hue-rotate('+hue+'deg)">'+art+'</g></svg>';
  }
  // Shape, lettering, shadow and illustration are chosen as a set. Manual
  // wallpapers override the illustration without changing control geometry.
  const styles={
    'Pearl Mint':[.94,'round','pearl','#a7eada'],
    Cosmos:[.73,'sans','orbit','#9b83ff'],
    Lagoon:[1.2,'round','tide','#4edbc8'],
    Sakura:[1.55,'serif','blossom','#ff99a5'],
    Midnight:[.68,'sans','city','#787cff'],
    Citrus:[1.3,'round','citrus','#ffcc51'],
    Graphite:[.25,'mono','draft','#718189'],
    Lavender:[1.14,'serif','fold','#bbabff'],
    Matcha:[.84,'serif','leaf','#9bc975'],
    'Neon Reef':[.48,'sans','reef','#008fcf'],
    'High contrast':[.24,'sans','solid','#000000'],
    'Solar Flare':[.5,'round','sun','#fb5342'],
    Glacier:[.42,'sans','ice','#7ecfff'],
    Borealis:[.9,'sans','lights','#6364ff'],
    Ultraviolet:[.3,'mono','arcade','#8657ff'],
    'Mint Chip':[1.45,'round','sprinkles','#8dddba'],
    Dusk:[.87,'serif','valley','#ac68b1'],
    Stardust:[1.08,'serif','star','#ffc184'],
    'Laser Blue':[.18,'mono','beam','#1440ce'],
    'Frutiger Aero':[1.4,'round','bubble','#4acee6'],
    'Cloud Parade':[1.25,'round','parade','#ffc09a'],
    'Moon Aquarium':[1.05,'sans','fish','#1479af'],
    'Cloud Harbor':[1.11,'round','harbor','#59cefb'],
    'Dusk Harbor':[1.11,'round','duskport','#ae77c5'],
    'Sakura Local':[1.1,'round','local','#ec6e84'],
    'Lantern Line':[1.1,'round','lantern','#e99752'],
    'Mint Waves':[1.05,'round','mintwave','#34c1a8'],
    'Night Glass':[1.05,'round','nightglass','#9bb9ef'],
    'Opal Tide':[1.18,'round','opal','#3ab898'],
    'Pocket Glass':[1.12,'round','pocket','#45cfbf'],
    'Moonlit Glass':[1.12,'round','moonlit','#969bea']
  };
  const typefaces={round:'Nunito,ui-rounded,"Arial Rounded MT Bold",sans-serif',sans:'system-ui,sans-serif',serif:'Georgia,"Noto Serif",serif',mono:'"Roboto Mono",ui-monospace,monospace'};
  function edition(key,dark,lower=document.documentElement.dataset.screen==='lower'){
    if(key==='Mint Waves'||key==='Night Glass'||key==='Opal Tide'||key==='Pocket Glass'||key==='Moonlit Glass')return scene(key,dark,lower);
    const [,,motif,second]=styles[key];
    if(motif==='local'||motif==='lantern')return scene(key,dark,lower);
    if(motif==='harbor'||motif==='duskport')return scene(key,dark,lower);
    if(motif==='pearl')return scene('Pearl Plaza',dark,lower);
    if(motif==='solid')return '';
    if(motif==='valley')return scene('Twilight Lake',true,lower);
    if(motif==='parade')return scene('Cloud Picnic',false,lower);
    const w=lower?1240:1920;
    const [bg,accent,,panel]=palettes[key],glint=dark?'#efffff':'#ffffff';
    const at=(x,y,size,angle,art,opacity=1)=>group('translate('+x+' '+y+') rotate('+angle+') scale('+size+')',art,opacity);
    const rim=(n,fn)=>many(n,i=>fn(i,i%2?w-(40+(i*149)%(w*.205)):38+i*137%(w*.205),154+(i*271)%890));
    const specks=rim(48,(i,x,y)=>dot(x,y,1+i%4,glint,.22+i%5*.11));
    const ring=(x,y,r,c,s,a)=>'<circle cx="'+x+'" cy="'+y+'" r="'+r+'" fill="none" stroke="'+c+'" stroke-width="'+s+'" opacity="'+a+'"/>';
    const star=path('M0 -39Q4 -4 31 0Q4 4 0 39Q-4 4 -31 0Q-4 -4 0 -39',accent);
    const flora=motif==='blossom';
    let art='';
    switch(motif){
      case 'orbit':
        art=specks+at(w*.86,lower?880:301,lower?.64:1,-23,dot(0,0,125,'url(#orb)')+ring(0,0,151,accent,2,.54)+'<ellipse rx="226" ry="39" stroke="'+accent+'" fill="none" stroke-width="9"/>')+
          at(160,720,.44,0,dot(0,0,170,'url(#orb)')+ring(0,0,219,glint,3,.6));break;
      case 'tide':case 'lights':case 'reef':
        art=many(18,i=>line('M-50 '+(740+i*21)+' C'+w*.27+' '+(motif==='lights'?50+i*23:1360-i*18)+' '+w*.68+' '+(motif==='reef'?365+i*14:1090-i*14)+' '+(w+40)+' '+(255+i*37),i<9?second:accent,motif==='lights'?38:5,motif==='lights'?.09:.28));
        if(motif==='reef')art+=rim(25,(i,x,y)=>ring(x,y,8+i%6*7,accent,3,.4));
        break;
      case 'blossom':case 'leaf':
        art=rim(16,(i,x,y)=>at(x,y,.37+(i%4)*.21,i*29,flora?
          many(5,j=>at(0,0,1,j*72,path('M0 0Q-53 -32 -14 -83L0 -73L14 -83Q53 -32 0 0',i%2?second:glint)))+dot(0,0,10,accent):
          path('M0 0Q-128 -47 -62 -176Q51 -124 0 0',i%2?second:accent)+line('M0 0L-56 -145',glint,4,.86),.28+i%3*.17));break;
      case 'city':
        art=dot(w*.81,355,90,'url(#orb)')+specks+many(42,i=>{
          const h=82+(i*83%320)*Math.abs(1-i/21);
          return at(w*i/42,1080,1,0,path('M0 0v-'+h+'h'+(w/42+2)+'V0Z',i%3?panel:second)+many(4,j=>dot(13,-h+18+24*j,4,accent,.75)),.73);
        });break;
      case 'citrus':case 'sun':
        art=at(w*.85,lower?892:345,lower?.68:1,12,dot(0,0,183,'url(#orb)')+ring(0,0,192,accent,7,.7)+
          many(motif==='sun'?36:10,i=>at(0,0,1,i*(motif==='sun'?10:36),line(motif==='sun'?'M0 -222V-371':'M0 -12V-163',motif==='sun'?accent:glint,8,.62))))+specks;break;
      case 'draft':case 'arcade':case 'beam':
        art=many(14,i=>line('M0 '+(825+i*i*1.6)+'H'+w,accent,2,.26))+many(27,i=>line('M'+w*.5+' 712L'+(i-7)*w/12+' 1160',second,3,.53));
        if(motif==='draft')art+=rim(12,(i,x,y)=>line('M'+(x-15)+' '+y+'h30m-15 -15v30',accent,3,.56));
        else art+=rim(9,(i,x,y)=>at(x,y,.56+i%3*.24,motif==='beam'?45:0,line(motif==='beam'?'M0 0V-220M16 0V-137':'M-42 -42H42V42H-42Z',i%2?accent:second,8,.55)));break;
      case 'fold':case 'ice':
        art=many(11,i=>at(w*i/10,1080,1,0,path('M-260 0L0 -'+(110+i*73%300)+'L185 0Z',i%2?second:accent,.24)+path('M0 -'+(110+i*73%300)+'L185 0H-88Z',glint,.46)));
        if(motif==='ice')art+=rim(9,(i,x,y)=>at(x,y,.6,30,many(6,j=>at(0,0,1,j*60,line('M0 0V-61M-14 -47L0 -33L14 -47',accent,4,.46)))));break;
      case 'sprinkles':art=rim(55,(i,x,y)=>at(x,y,.8,i*39,'<rect x="-8" y="-24" width="16" height="48" rx="8" fill="'+[second,accent,'#774735',glint][i%4]+'"/>',.48));break;
      case 'star':art=rim(25,(i,x,y)=>at(x,y,.35+i%5*.28,13,star,.52))+ring(w*.83,292,152,second,4,.83);break;
      case 'fish':case 'bubble':
        art=rim(17,(i,x,y)=>at(x,y,.3+i%6*.21,i*5,dot(0,0,72,'url(#orb)',.32)+ring(0,0,72,glint,3,.7)+dot(-22,-37,13,glint,.75)));
        if(motif==='fish')art+=rim(6,(i,x,y)=>at(x,y,.5+i%3*.28,0,path('M-44 0Q7 -69 73 0Q7 69 -44 0L-87 31V-31Z',accent,.62)+dot(41,-6,5,bg)));break;
    }
    if(['orbit','sun','citrus','star','fish','bubble','blossom','leaf','sprinkles'].includes(motif))
      art='<g class="live-hover">'+art+'</g>';
    const defs='<linearGradient id="orb" x2=".3" y2="1"><stop stop-color="'+glint+'"/><stop offset=".35" stop-color="'+second+'"/><stop offset="1" stop-color="'+accent+'"/></linearGradient><radialGradient id="bloom"><stop stop-color="'+panel+'"/><stop offset="1" stop-color="'+bg+'"/></radialGradient>';
    return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 '+w+' 1080" preserveAspectRatio="xMidYMid slice"><defs>'+defs+'</defs><rect width="100%" height="100%" fill="url(#bloom)"/>'+dot(lower?w:0,lower?1040:0,720,second,.12)+group(lower?'translate('+w+' 0) scale(-1 1)':'translate(0 0)',art,lower?.65:1)+'</svg>';
  }
  // Separate layers for the two physical screens. Motion uses the compositor
  // clock only. No per-frame DOM writes, timers, asset downloads or random seeds.
  // Four independent details at the margins, drawn in the vocabulary of
  // the chosen scenery. Keep the focus lane clear on either display role.
  function detailIcons(kind,w,dark) {
    const cool=dark?'#a8edff':'#25adbe';
    const white='#fff';
    let icon;
    switch(kind){
      case 'tide': case 'reef': case 'bubble': case 'fish':
        icon=dot(0,0,29,'#72f6fc',.37)+'<circle r="29" fill="none" stroke="white" stroke-width="4"/>'+
          dot(-8,-14,6,white)+dot(8,-16,3,white);break;
      case 'leaf': case 'local': case 'blossom': case 'lantern': case 'sprinkles':
        icon=many(5,i=>group('rotate('+72*i+')',path('M0 1Q-22 -23 -3 -33L0 -28L3 -33Q22 -23 0 1',
          kind==='leaf'?'#90de87':kind==='lantern'?'#ffd081':'#ff93ae')))+dot(0,0,7,'#fff7c1');break;
      case 'parade': case 'valley': case 'harbor': case 'duskport':
        icon=path('M-37 0Q-21 -21 0 -4Q19 -28 39 -10Q15 -15 1 8Q-18 -9 -37 0',dark?'#ffe6a2':'#3882ae');break;
      case 'ice': case 'fold':
        icon=many(6,i=>group('rotate('+i*60+')',line('M0 0V-37M-9 -29L0 -20L9 -29',cool,5)));break;
      case 'arcade': case 'city': case 'draft': case 'beam': case 'pearl':
        icon=path('M-31 -10H-10V-31H10V-10H31V10H10V31H-10V10H-31Z',cool)+
          line('M-29 -6H-6V-27',white,4,.82);break;
      case 'sun': case 'citrus':
        icon=dot(0,0,20,'#ffc448')+many(8,i=>group('rotate('+45*i+')',line('M0 -25V-35','#ffb849',5)));break;
      default:
        icon=path('M0 -37Q4 -4 29 0Q4 4 0 37Q-4 4 -29 0Q-4 -4 0 -37',dark?white:cool)+dot(23,-20,5,white);
    }
    const sites=w===1240?[[102,287],[w-107,381],[w-99,790],[94,708]]:
      [[181,341],[w-290,215],[w-153,666],[303,798]];
    return sites.map(([x,y],i)=>group('translate('+x+' '+y+')',WallArt.float(icon,x,y,i%2?.82:1.06),
      kind==='solid'||kind==='photo'?.40:.82)).join('');
  }
  function liveArt(svg, sceneName, motif, dark) {
    const lower=document.documentElement.dataset.screen==='lower';
    const w=lower?1240:1920;
    const tint=dark?'#c4fbff':'#ffffff';
    const kind=motif||({
      'Twilight Lake':'valley','Cloud Picnic':'parade','Midnight Silk':'silk',
      Orbit:'orbit',Archipelago:'tide',Afterglow:'sun',Skyline:'city',
      Tidepool:'reef',Herbarium:'leaf',Alpenglow:'ice',Aurora:'lights',Arcade:'arcade',
      Plain:'solid','Frutiger Aero':'bubble','Cloud Parade':'parade','Moon Aquarium':'fish',
      'Pearl Plaza':'pearl','Cloud Harbor':'harbor','Dusk Harbor':'duskport',
      'Sakura Local':'local','Lantern Line':'lantern','Mint Waves':'mintwave','Night Glass':'nightglass','Opal Tide':'opal','Pocket Glass':'pocket','Moonlit Glass':'moonlit'
    })[sceneName];
    layer.dataset.landscape=kind;
    // The moving shapes are part of this scene so its static and Auto versions match.
    if(kind==='opal'||kind==='pocket'||kind==='moonlit')return svg;
    if(!svg)svg='<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 '+w+' 1080" preserveAspectRatio="xMidYMid slice"></svg>';
    const track=(name,art)=>'<g class="live-'+name+'">'+art+'</g>';
    const rim=(n,fn)=>many(n,i=>{
      const margin=42+i*139%(w*.205);
      return fn(i,i%2?w-margin:margin,102+(i*239)%888);
    });
    const spark=path('M0 -18 Q2 -2 14 0 Q2 2 0 18 Q-2 2 -14 0 Q-2 -2 0 -18',tint);
    const stars=()=>track('glint',rim(14,(i,x,y)=>group('translate('+x+' '+y+') scale('+(i%3*.28+.48)+')',spark,.76)));
    const wash=dark?'#4fa9d7':'#83e4d0';
    const band=(y,depth,color,opacity)=>{
      const edge='M-220 '+y+' C'+w*.25+' '+(y-depth)+' '+w*.64+' '+(y+depth)+' '+(w+220)+' '+(y-45);
      return path(edge+' v90 C'+w*.7+' '+(y+depth+28)+' '+w*.3+' '+(y-depth+156)+' -220 '+(y+76)+'Z',color,opacity)
        +line(edge,tint,3,opacity*1.65);
    };
    // Each path repeats every 1440 units, so the first and last animation
    // frames are identical. The wave keeps travelling through its extrema.
    function surf(name,y,height,color,opacity){
      const edge='M-1440 '+y+(' q180 '+(-height)+' 360 0 t360 0 t360 0 t360 0').repeat(3);
      const tail=(' q-180 '+(-height*.35)+' -360 0 t-360 0 t-360 0 t-360 0').repeat(3);
      const water=path(edge+' v104'+tail+'Z',color,opacity);
      const froth=line(edge,tint,6,dark?.38:.87)+group('translate(0 15)',line(edge,color,3,.62));
      const pearls=many(6,i=>dot(i*720-1260,y-height*.5,8,tint,.90)+dot(i*720-1233,y-height*.5-13,4,tint,.76));
      return track(name,water+froth+pearls);
    }
    const crest=(y,h,color,alpha)=>surf('crest',y,h,color,alpha);
    const foam=(y,h,color,alpha)=>surf('foam',y,-h,color,alpha);
    const reflections=()=>track('current',many(24,i=>{
      const x=i*317%w,y=lower?216+i*117%831:894+i*61%172;
      return line('M'+x+' '+y+'h'+(22+i%4*17),tint,3+i%3,.52);
    }));
    let art='';
    switch(kind){
      case 'mintwave': case 'nightglass': case 'pearl':
        art=crest(lower?780:559,162,dark?'#5ae1ef':'#1cbfa9',dark?.27:.31)+
          foam(lower?853:637,146,dark?'#69a8ff':'#70e7e7',dark?.23:.46);
        break;
      case 'parade': case 'harbor': case 'duskport': case 'valley':
        // The same breeze moves distant clouds, then ripples across the inlet.
        art=track('breeze',many(5,i=>group('translate('+(w*(i+.18)/5)+' '+(lower?95+i%3*42:180+i*131%334)+') scale('+(i%3*.24+.62)+')',
          path('M-115 0Q-112 -23 -76 -23Q-58 -58 -24 -42Q27 -114 73 -23Q121 -20 124 0Z',tint,kind==='duskport'?.14:.36))));
        art+=kind==='parade'?stars():reflections();
        break;
      case 'local': case 'lantern': case 'blossom': case 'leaf': case 'sprinkles':
        art=track('petals',rim(16,(i,x,y)=>group('translate('+x+' '+y+') rotate('+(i*76)+') scale('+(i%4*.21+.56)+')',
          kind==='leaf'?path('M-9 15Q-23 -9 15 -22Q21 9 -9 15','#71c991'):
          path('M0 20Q-28 -8 -10 -20L-5 -11L1 -20Q22 -9 0 20',kind==='lantern'?'#ffcd74':i%3?'#ff99b3':'#fff4da'),.76)));
        art+=kind==='local'||kind==='lantern'?reflections():stars();
        break;
      case 'fish': case 'bubble': case 'reef': case 'tide':
        art=track('bubbles',rim(19,(i,x,y)=>{
          const r=8+i%6*5;
          return '<circle cx="'+x+'" cy="'+y+'" r="'+r+'" stroke="'+tint+'" stroke-width="3" fill="#6edcf4" fill-opacity=".12" opacity=".65"/>'+
            dot(x-r*.33,y-r*.47,r*.19,tint,.88);
        }))+foam(lower?815:1010,160,'#45bde3',.27);
        break;
      case 'orbit': case 'star': case 'silk': case 'lights':
        art=track('aurora',many(4,i=>band(398+i*76,712-i*165,i%2?'#38efc0':'#8f8ef8',.09)))+stars();
        break;
      case 'city': case 'arcade': case 'draft': case 'beam':
        art=track('pulse',rim(22,(i,x,y)=>line('M'+x+' '+y+'l'+(i%2?36:-36)+' -41v-31',
            i%3?tint:'#77e5fc',2+i%4,.45)+dot(x,y,5,tint,.75)))+stars();
        break;
      case 'sun': case 'citrus':
        art=track('sun',many(7,i=>path('M'+(w*.8+i*53)+' -50l'+(-w*.37)+' 1060h'+(65+i*12)+'Z','#ffd08b',.105)))+stars();
        break;
      case 'ice': case 'fold':
        art=track('snow',rim(28,(i,x,y)=>group('translate('+x+' '+y+') rotate(45)',
          path('M-9 -9H9V9H-9Z',i%3?tint:'#96cfed',.70))))+stars();
        break;
      case 'solid':
        // Preserve a plain field and keep the light confined to its outer edges.
        art=crest(964,144,wash,.29);
        break;
    }
    // Ripples continue under the boats and trains. Keep the sky and labels clear.
    if(['valley','local','lantern','harbor','duskport'].includes(kind))
      art+=crest(lower?778:997,114,dark?'#90bfff':'#75eddc',.32);
    if(['sun','citrus','parade','blossom','leaf','sprinkles','ice','fold'].includes(kind))
      art+=foam(lower?820:1014,172,tint,dark?.13:.30);
    if(['arcade','city','draft','beam'].includes(kind))
      art+=crest(lower?830:994,89,dark?'#7ceaff':'#3fa8ca',.22);
    if(kind!=='mintwave'&&kind!=='nightglass')art+=detailIcons(kind,w,dark);
    return svg.replace('</svg>','<g class="live-scene">'+art+'</g></svg>');
  }

  // A visible WebView can retain its picture with a stalled animation clock.
  // Check the timeline on scene changes and after resume, never on every frame.
  let checkTimer=0, paintTimer=0, surface=null, monitored=null;
  let glyphs=[];
  let pace=1, phase=0, iconMode='All';
  // Only touch tracks belonging to the scenery layer. Cartridge and menu
  // animations have separate clocks. Changing playback rate preserves phase.
  function paceTracks(target=layer){
    try{
      for(const animation of target.getAnimations({subtree:target===layer})){
        if(animation.playbackRate!==pace)animation.playbackRate=pace;
      }
    }catch{ /* The compatibility renderer also applies the selected rate. */ }
  }
  function setDensity(){
    const icons=layer.querySelectorAll('.live-icon');
    for(let i=0;i<icons.length;i++){
      const skip=iconMode==='None'||(iconMode==='Half'&&i%2===1);
      icons[i].toggleAttribute('data-quiet',skip);
    }
  }
  let forced=false, liveStatus='Off', sleeping=false;
  const reduced=()=>matchMedia('(prefers-reduced-motion:reduce)').matches;
  function stopPlayback(){
    clearTimeout(checkTimer);
    if(paintTimer)cancelAnimationFrame(paintTimer);
    paintTimer=0;
    if(surface){
      surface.style.removeProperty('transform');
      for(const g of glyphs)g.style.removeProperty('transform');
      glyphs=[];
      surface=null;
    }
    monitored=null;
  }
  function playback(){
    if(!layer)return;
    const root=layer.firstElementChild;
    const quiet=layer.dataset.moving!=='yes'||sleeping||document.hidden||reduced();
    if(quiet||!root){
      stopPlayback();
      liveStatus=quiet?'Paused':'Waiting';
      return;
    }
    if(monitored===root)return;
    if(pace!==1)paceTracks();
    stopPlayback();
    monitored=root;
    function compatibility(){
      surface=layer.querySelector('.live-scene,.live-photo');
      if(!surface){liveStatus='Waiting';return;}
      // Follow the display clock even on the compatibility path. No image decoding or per-frame layout reads.
      liveStatus='Compatibility';
      glyphs=Array.from(layer.querySelectorAll('.live-icon:not([data-quiet])')).slice(0,14);
      const photo=surface.classList.contains('live-photo');
      function paint(){
        if(!surface||document.hidden||sleeping)return;
        const t=performance.now()/1000*pace+phase;
        const x=Math.sin(t*.89)*(photo?8:104),y=Math.cos(t*1.31)*(photo?4:55);
        const unit=photo?'%':'px';
        surface.style.setProperty('transform','translate('+x.toFixed(2)+unit+','+y.toFixed(2)+unit+')','important');
        for(let i=0;i<glyphs.length;i++){
          const a=t*(.61+.045*(i%6))+i*2.3;
          glyphs[i].style.setProperty('transform','translate('+(28*Math.cos(a)).toFixed(1)+'px,'+
            (46*Math.sin(a)).toFixed(1)+'px) rotate('+(12*Math.sin(a+.3)).toFixed(1)+'deg)','important');
        }
        paintTimer=requestAnimationFrame(paint);
      }
      paint();
    }
    if(forced)return compatibility();
    liveStatus='Starting';
    function inspect(){
      let tracks=[];
      try{tracks=layer.getAnimations({subtree:true}).filter(a=>a.effect.getTiming().iterations===Infinity);}
      catch{compatibility();return;}
      const before=tracks.map(a=>a.currentTime);
      checkTimer=setTimeout(()=>{
        if(!tracks.some((a,i)=>a.currentTime>before[i]))return compatibility();
        liveStatus='Live';
        checkTimer=setTimeout(inspect,15000);
      },850);
    }
    checkTimer=setTimeout(inspect,160);
  }
  function wallpaper(name,accent,scene,moving,url,dim,compat=false,options={}){
    const next=options.wallPace==='Slow'?.5:options.wallPace==='Lively'?1.5:1;
    const oldRate=pace;
    if(next!==pace){
      // Compatibility mode uses a monotonic timebase. Keep the current pose.
      phase+=(pace-next)*performance.now()/1000;
      pace=next;
    }
    const root=document.documentElement;
    const density=root.dataset.screen==='lower'?options.lowerIcons:options.upperIcons;
    const mode=root.dataset.shapes==='Off'?'None':['None','Half'].includes(density)?density:'All';
    const changed=mode!==iconMode;
    if(forced!==compat||changed)stopPlayback();
    iconMode=mode;
    forced=compat;
    const old=layer?.firstElementChild;
    apply(name,accent,scene,moving,url,dim);
    // A photo can keep its image while redrawing the icon overlay on swap.
    if(changed||old!==layer.firstElementChild||scene==='Custom')setDensity();
    if(next!==oldRate && (next===1||monitored===layer.firstElementChild))paceTracks();
    playback();
  }


  function pause(stopped){
    sleeping=!!stopped;
    playback();
    if(layer)layer.classList.toggle('live-paused',!!stopped);
  }

  let layer,previous;
  const contrast=color=>{
    const [r,g,b]=color.slice(1).match(/../g).map(n=>parseInt(n,16)/255).map(n=>n<=.04045?n/12.92:((n+.055)/1.055)**2.4);
    return r*.2126+g*.7152+b*.0722>.179?'#000000':'#ffffff';
  };
  function apply(name, customAccent, wallpaper='Auto', animated=true, photoURL='', dim=35) {
    const root=document.documentElement,key=names.includes(name)?name:names[0],values=palettes[key].slice();
    if (typeof customAccent==='string' && /^#[a-f0-9]{6}$/i.test(customAccent))values[1]=customAccent;
    const dark=contrast(values[0])==='#ffffff';
    const [radius,font,motif,trim]=styles[key];
    root.style.setProperty('--type',typefaces[font]);
    root.style.setProperty('--facet',radius+'em');
    root.style.setProperty('--keyline',key==='High contrast'?'#ffffff':!globalThis.CSS?.supports?.('color','color-mix(in srgb,red,blue)')?values[1]+'88':'color-mix(in srgb,'+values[1]+' 45%,'+values[3]+')');
    root.style.setProperty('--depth',font==='mono'?'0 .18em 0 '+trim+'77':'0 .22em .58em '+(dark?'#0006':'#19314d23'));
    root.dataset.edition=motif;
    root.dataset.theme=key;
    root.dataset.tone=dark?'dark':'light';
    root.style.colorScheme=root.dataset.tone;
    ['bg','accent','ink','panel','muted'].forEach((token,i)=>root.style.setProperty('--'+token,values[i]));
    root.style.setProperty('--accent-ink',contrast(values[1]));
    if (!document.body)return;
    if(!layer){
      layer=document.createElement('div');
      layer.id='tb-sky';
      layer.addEventListener?.('animationstart',e=>{
        if(pace!==1)paceTracks(e.target);
      });
      layer.setAttribute('aria-hidden','true');
      document.body.prepend(layer);
      layer.hidden=document.hidden;
      document.addEventListener('visibilitychange',()=>{layer.hidden=document.hidden;playback();});
      matchMedia('(prefers-reduced-motion:reduce)').addEventListener?.('change',playback);
    }
    const choice=wallpapers.includes(wallpaper)&&wallpaper!=='Auto'?wallpaper:values[5];
    layer.dataset.moving=animated?'yes':'no';
    root.dataset.wallpaper=choice;
    if(choice==='Custom' && typeof photoURL==='string' &&
        (/^blob:[^\s]+$/.test(photoURL)||/^https:\/\/appassets\.androidplatform\.net\/cover\/wallpaper(?:\?v=[0-9a-zA-Z_-]+)?$/.test(photoURL))){
      if(previous!==photoURL){
        previous=photoURL;
        const img=document.createElement('img');
        img.alt='';
        img.onerror=()=>{if(previous===photoURL){previous=undefined;layer.innerHTML=liveArt(edition(key,dark),values[5],motif,dark);setDensity();playback();}};
        const light=document.createElement('span');
        light.className='live-photo';
        const overlay=document.createElementNS('http://www.w3.org/2000/svg','svg');
        overlay.setAttribute('class','live-photo-icons');
        overlay.setAttribute('preserveAspectRatio','xMidYMid slice');
        layer.replaceChildren(img,light,overlay);
        img.src=photoURL;
      }
      const overlay=layer.querySelector('.live-photo-icons');
      const width=root.dataset.screen==='lower'?1240:1920;
      if(overlay&&overlay.dataset.width!==String(width)){
        overlay.dataset.width=String(width);
        overlay.setAttribute('viewBox','0 0 '+width+' 1080');
        overlay.innerHTML=detailIcons('photo',width,true);
      }
      layer.style.setProperty('--dim',String(Math.min(100,Math.max(0,Number(dim)||0))/100));
      return;
    }
    const automatic=wallpaper==='Auto'||!wallpapers.includes(wallpaper);
    const signature=(automatic?'auto:'+key:choice)+dark+root.dataset.screen;
    if(previous!==signature){
      previous=signature;
      const art=automatic?edition(key,dark):scene(choice,dark);
      layer.innerHTML=liveArt(art,choice,automatic?motif:'',dark);
    }
  }
  function decorate(button,label){
    if(typeof label!=='string'||!button.classList?.add)return;
    if(names.includes(label)){
      const [base,accent,fg]=palettes[label];
      button.classList.add('tb-sample');
      button.style.setProperty('--sample',`linear-gradient(120deg,${base} 0 42%,${accent} 43% 72%,${fg} 73%)`);
    }else if(wallpapers.includes(label)){
      const gradient=['#78fff3,#8365e8','#604b95,#ffac87','#7adbe7,#ffefa8','#0a1121,#384864','#0f1948,#866bfc','#8fd6eb,#267abf','#ffec8e,#dc4c90','#412881,#dd92ff','#12518d,#69e8d6','#77ce9e,#f2a195','#ffe0cd,#859bee','#051e2b,#58eac8','#632595,#ff8e6e','var(--bg),var(--bg)','#fdc985,#e28ac4,#5c64db','#78e1fa,#beeace','#fff3ad,#ef7673','#111631,#375267','#e3f2f4,#ffffff,#8be1d6'];
      button.classList.add('tb-sample');
      button.style.setProperty('--sample','linear-gradient(145deg,'+gradient[wallpapers.indexOf(label)]+')');
    }
  }
  // Generate studio art from the same bundled vectors as the displays.
  // Each CSS image keeps gradient identifiers in its own SVG document.
  function swatch(name){
    if(!names.includes(name))return 'none';
    const art=edition(name,contrast(palettes[name][0])==='#ffffff',false);
    return art?'url("data:image/svg+xml;charset=utf-8,'+encodeURIComponent(art)+'")':'none';
  }
  window.Themes=Object.freeze({names,wallpapers,apply:wallpaper,pause,decorate,swatch,playback:()=>liveStatus});
})();

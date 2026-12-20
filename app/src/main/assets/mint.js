// Cartigan R10 • a continuous, two-display glass wallpaper.
// Baked vector gradients avoid expensive blur/backdrop filters and canvas readback.
window.WallArt=(()=>{
  'use strict';
  // Position the anchor on the outer group and rotate artwork at its own
  // local origin. Distinct periods keep nearby icons from marching together.
  function float(art,x,y,scale=1){
    const seed=x*7+y*11;
    const delay=-(seed%73)/10;
    const period=7.6+(seed%43)/10;
    return '<g class="live-icon" style="--period:'+period+'s;--offset:'+delay+'s;--way:'+
      (seed%2?'reverse':'normal')+'"><g transform="scale('+scale+')">'+art+'</g></g>';
  }
  function draw(lower,night){
    const w=lower?1240:1920;
    const c=night?
      ['#0c1830','#142745','#173954','#102840','#204e67','#153955','#264655','#5bebdf','#80e9ff','#aaaaff','#365f86']:
      ['#f7fcfc','#ffffff','#fcfffe','#ebfcf6','#b2f7e8','#6ce4cc','#30bfad','#10ac94','#24afd7','#76d6c8','#75c5b8'];
    const [edge,white,ground,foam,ice,mint,teal,green,blue,glint,stroke]=c;
    const ramp=(name,vals,x='0',y='1')=>`<linearGradient id="mw-${name}" x2="${x}" y2="${y}">${vals.map((v,i)=>`<stop offset="${i/(vals.length-1)}" stop-color="${v}"/>`).join('')}</linearGradient>`;
    const color=night?'#99f9ff':'#ffffff',line=night?'#52dddc':'#8dbfb5';
    const defs=`<defs>
    ${ramp('sky',[edge,white,ground,foam])}
    ${ramp('wave',[ice,mint,teal,ice],'1','.32')}
    ${ramp('shine',[foam,white,ice,mint,foam],'1','.12')}
    ${ramp('rim',[color,glint,color,stroke,color],'.8','1')}
    ${ramp('block',[color,foam,ice,mint],'.43','1')}
    ${ramp('side',[teal,mint,ice,teal],'.1','1')}
    ${ramp('facet',[color,white,ice,foam],'.33','1')}
    ${ramp('facet2',[foam,ice,mint,teal],'.8','1')}
    <radialGradient id="mw-halo"><stop stop-color="${white}"/><stop offset="1" stop-color="${white}" stop-opacity="0"/></radialGradient>
    <radialGradient id="mw-orb" cx=".32" cy=".23" r=".78"><stop stop-color="${color}"/><stop offset=".4" stop-color="${foam}"/><stop offset=".85" stop-color="${teal}"/><stop offset="1" stop-color="${ice}"/></radialGradient>
    <pattern id="mw-dots" width="26" height="26" patternUnits="userSpaceOnUse"><circle cx="3" cy="3" r="1.8" fill="${line}"/></pattern>
    <pattern id="mw-weave" width="8" height="8" patternUnits="userSpaceOnUse"><path d="M0 8L8 0" stroke="${color}" stroke-width="1.2"/></pattern>
    <g id="mw-cube" stroke-linejoin="round">
      <path d="M0 -90 85 -49 87 49 0 93 -87 49 -85 -49Z" fill="url(#mw-side)" stroke="${stroke}" stroke-width="5"/>
      <path d="M-84 -47 -1 -7 0 88 -84 47Z" fill="url(#mw-block)" stroke="url(#mw-rim)" stroke-width="4"/>
      <path d="M0 -6 84 -47 85 47 0 89Z" fill="url(#mw-facet2)" stroke="url(#mw-rim)" stroke-width="4"/>
      <path d="M0 -89 84 -47 0 -5 -84 -47Z" fill="url(#mw-facet)" stroke="${color}" stroke-width="4"/>
      <path d="M-77 -39 -7 -5 -7 12 -77 31Z" fill="${color}" opacity=".46"/>
      <path d="M8 6 77 -29 77 -37 8 -3Z" fill="${color}" opacity=".45"/>
      <path d="M-55 -58 0 -84 63 -53" stroke="${color}" fill="none" stroke-width="3"/>
      ${night?'':'<path d="M-84 -46L0 -4L84 -46M0 -4V88" fill="none" stroke="white" stroke-width="5" stroke-linecap="round"/><path d="M-83 -39V46L-48 65M73 49L16 80" fill="none" stroke="#e3fff9" stroke-width="3"/><path d="M-55 -42L-23 -58L15 -58L-22 -33Z" fill="white" opacity=".75"/>'}
    </g>
    <g id="mw-pill"><rect x="-62" y="-54" width="132" height="132" rx="30" fill="url(#mw-side)" stroke="${stroke}" stroke-width="3"/><rect x="-70" y="-70" width="132" height="132" rx="30" fill="url(#mw-block)" stroke="url(#mw-rim)" stroke-width="5"/><path d="M-61 0V-37Q-61-61-36-61H34Q54-61 54-42L54-27Q0-30-61 0" fill="${color}" opacity=".55"/>${night?'':'<rect x="-64" y="-64" width="120" height="120" rx="24" fill="none" stroke="white" stroke-width="3" opacity=".83"/><path d="M-36 -55H18" stroke="white" stroke-width="7" stroke-linecap="round"/>'}</g>
    <path id="mw-cross" d="M-14 -62Q-21-62-21-55V-22H-55Q-62-22-62-15V15Q-62 22-55 22H-21V55Q-21 62-14 62H14Q21 62 21 55V22H55Q62 22 62 15V-15Q62-22 55-22H21V-55Q21-62 14-62Z"/>
    <g id="mw-plus"><use href="#mw-cross" x="4" y="10" fill="url(#mw-side)" stroke="${stroke}" stroke-width="3"/><use href="#mw-cross" fill="url(#mw-block)" stroke="url(#mw-rim)" stroke-width="4"/></g>
    <g id="mw-ring"><circle cy="7" r="41" stroke="url(#mw-side)" fill="none" stroke-width="18"/><circle r="41" stroke="url(#mw-rim)" fill="none" stroke-width="18"/><circle r="41" stroke="url(#mw-block)" fill="none" stroke-width="13"/>${night?'':'<path d="M-44 -6A45 45 0 0 1 12 -44M-16 30A35 35 0 0 0 34 8" fill="none" stroke="white" stroke-width="4" stroke-linecap="round"/>'}</g>
    <g id="mw-ball"><circle r="34" fill="url(#mw-orb)" stroke="url(#mw-rim)" stroke-width="2"/><ellipse cx="-11" cy="-14" rx="12" ry="7" fill="white" transform="rotate(-25 -11 -14)" opacity=".78"/></g>
    </defs>`;
    // Leave the central label and cartridge isolated from horizon detail.
    const path=(d,fill,opacity)=>`<path d="${d} L${w+20} 1100H-20Z" fill="url(#mw-${fill})" opacity="${opacity}"/>`;
    const seam=(d,a,b)=>`<path d="${d}" fill="none" stroke="${a}" stroke-width="${b}" stroke-linecap="round"/>`;
    const shape=([id,x,y,s,deg,op])=>{
      const icon='<use href="#mw-'+id+'" transform="rotate('+deg+') scale('+s+')"/>';
      const alpha=lower?Math.min(.95,op*1.82):night?Math.min(1,op*1.35):op;
      return '<g transform="translate('+x+' '+y+')" opacity="'+alpha+'">'+float(icon,x,y)+'</g>';
    };
    // Float a handful of hand-lit glass shapes along the outer thirds. The
    // ribbons are closed paths so the mint ends at the crest, clear of labels.
    if(!night){
      const ribbon=(d,id,opacity,weight=4)=>'<path d="'+d+'" fill="url(#mw-'+id+')" opacity="'+opacity+'" stroke="white" stroke-width="'+weight+'"/>';
      const silk=(d,width=3)=>seam(d,'white',width);
      const water=lower?
        ribbon('M-60 -50H1300V125C890 -57 337 258 -60 67Z','drift',.34)+
        silk('M-60 33C300 216 858 -82 1300 75')+
        ribbon('M-60 808C305 1080 859 708 1300 897V1130H-60Z','drift',.32)+
        ribbon('M-60 886C353 1098 1023 664 1300 971V1130H-60Z','foam',.54)+
        ribbon('M-60 944C312 1140 1098 720 1300 998V1130H-60Z','tide',.31)+
        silk('M-60 914C410 1139 891 721 1300 983',5):
        ribbon('M-50 439C446 364 1236 1042 1970 403L1970 627C1083 955 760 536 -50 609Z','drift',.4)+
        ribbon('M-50 580C537 910 1326 260 1970 566L1970 695C1401 443 511 978 -50 686Z','foam',.47)+
        ribbon('M-50 637C471 359 1331 1184 1970 487L1970 644C1270 1193 513 503 -50 759Z','tide',.48)+
        silk('M-50 492C370 941 1479 300 1970 648',3)+
        silk('M-50 586C541 420 1270 1115 1970 544',5)+
        silk('M-50 716C488 441 1281 1108 1970 681',2);
      const near=lower?[['cube',87,372,.56,-14,.43],['ring',323,955,.66,0,.56],['ball',89,761,.74,0,.52]]:
        [['cube',251,393,1.06,-14,.98],['plus',481,205,.57,21,.78],['ball',91,593,.67,0,.89],['ring',421,706,.88,-13,.87],['pill',101,193,.29,-20,.44],['ball',369,277,.27,0,.75]];
      const far=lower?[['plus',1147,662,.67,15,.47],['ball',945,110,.72,0,.55]]:
        [['ring',1469,259,.70,16,.77],['pill',1669,376,.86,22,.97],['cube',1528,726,.68,15,.82],['plus',1804,590,.75,-15,.9],['ball',1406,474,.37,0,.81],['ball',1831,195,.54,0,.72]];
      return `<svg xmlns="http://www.w3.org/2000/svg" data-mint="day" viewBox="0 0 ${w} 1080" preserveAspectRatio="xMidYMid slice">${defs}
        <defs>
          ${ramp('shelf',['#d5f9ef','#eafffa','#f7fffb','#d0f6e9'])}
          ${ramp('drift',['#85ecce','#cbf9f0','#c4f6fb','#78ead3'],1,.16)}
          ${ramp('foam',['#cbfbf1','#f4fffc','#99efdb','#5dddd0','#b5ffdf'],1,.22)}
          ${ramp('tide',['#58d9c5','#a5f7df','#8ae5eb','#58d9ba','#71dec6'],1,.28)}
        </defs>
        <rect width="100%" height="100%" fill="url(#mw-${lower?'shelf':'sky'})"/>
        <rect width="100%" height="100%" opacity=".15" fill="url(#mw-dots)"/>
        <g class="live-ribbon">${water}</g>
        <ellipse cx="50%" cy="49%" rx="${lower?737:770}" ry="711" fill="url(#mw-halo)" opacity="${lower?.69:.96}"/>
        <g class="mw-near">${near.map(shape).join('')}</g>
        <g class="mw-far">${far.map(shape).join('')}</g>
      </svg>`;
    }
    const contours=lower?[
      'M-20 66 C330 268 777 -30 1260 96',
      'M-20 151 C421 266 732 6 1260 76',
      'M-20 889 C370 1048 874 788 1260 938',
      'M-20 914 C367 1105 850 807 1260 952',
      'M-20 956 C428 1120 890 827 1260 991'
    ]:[
      'M-20 450 C515 339 1180 1115 1940 428',
      'M-20 536 C584 874 1310 276 1940 595',
      'M-20 590 C550 414 1240 1142 1940 507',
      'M-20 625 C680 1016 1256 406 1940 660',
      'M-20 723 C644 477 1195 1158 1940 654'
    ];
    const left=lower?[['cube',89,365,.57,-10,.34],['ring',272,947,.73,0,.48]]:
      [['cube',264,392,1.05,-13,.91],['plus',473,215,.58,20,.76],['ball',90,573,.65,0,.76],['ring',430,667,.91,-12,.82],['pill',48,208,.34,-24,.46],['ball',347,260,.32,0,.85],['pill',590,493,.26,23,.45]];
    const right=lower?[['ball',920,110,.72,0,.5],['plus',1146,710,.70,12,.34]]:[['ring',1430,269,.63,19,.75],['pill',1663,364,.84,25,.86],['cube',1521,691,.78,16,.83],['plus',1810,594,.84,-16,.87],['ball',1385,506,.45,0,.77],['ball',1833,219,.67,0,.79],['pill',1332,809,.18,-19,.4]];
    const wave=lower?
      path(contours[0],'sky',.86)+path(contours[1],'facet',.43)+path(contours[2],'wave',.35)+path(contours[3],'shine',.8)+path(contours[4],'wave',.32):
      path(contours[0],'shine',.64)+path(contours[1],'wave',.36)+path(contours[2],'wave',.43)+path(contours[2],'weave',.25)+path(contours[3],'shine',.67)+path(contours[4],'sky',.81);
    const lines=contours.map((d,i)=>seam(d,color,[3,2,4,4,2][i])).join('');
    return `<svg xmlns="http://www.w3.org/2000/svg" data-mint="${night?'night':'day'}" viewBox="0 0 ${w} 1080" preserveAspectRatio="xMidYMid slice">${defs}
    <rect width="100%" height="100%" fill="url(#mw-${lower?'block':'sky'})"/>
    <g class="live-ribbon">${wave}</g>
    <g opacity="${night?.22:.68}">${lines}</g>
    <rect width="100%" height="100%" opacity="${lower?.25:.21}" fill="url(#mw-dots)"/>
    <ellipse cx="50%" cy="46%" rx="${lower?715:913}" ry="728" fill="url(#mw-halo)" opacity="${lower?.64:.97}"/>
    <g opacity="${night?.7:1}"><g class="mw-near">${left.map(shape).join('')}</g><g class="mw-far">${right.map(shape).join('')}</g></g>
    </svg>`;
  }
  return Object.freeze({draw,float});
})();

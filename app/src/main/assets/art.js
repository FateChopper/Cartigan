// Original miniature covers used only by the browser showcase.
(() => {
  const cache = [];
  const many=(n,f)=>Array.from({length:n},(_,i)=>f(i)).join('');
  const path=(color,d)=>`<path fill="#${color}" d="${d}"/>`;
  const dot=(x,y,r,c)=>`<circle cx="${x}" cy="${y}" r="${r}" fill="#${c}"/>`;
  const stars=many(42,i=>dot((i*89)%221,(i*i*19)%142,i%3===0?1.7:0.8,'fff'));
  const pines=(c,y)=>many(15,i=>`<g transform="translate(${i*18-7} ${y+(i*17%31)}) scale(${0.5+(i*8%11)/11})">${path(c,'M0 0l-9 21h4l-9 13h7l-11 18h36L7 34h7L5 21h4Z')}</g>`);
  const car=(c)=>`<g transform="translate(117 129) rotate(-9)">
    <ellipse rx="69" ry="13" fill="#17132c"/>
    ${path('211937','M-61 0l6-32 62-10 36 16 14 29-3 9h-11L38 4l-69 2-1 7h-18Z')}
    ${path(c,'M-64 0v-18l12-7 8-15 54-1 28 16 17 5 5 17-27 8Z')}
    ${path('182744','M-50-26l9-11 46-1 19 13Zm66-10 17 11h-5Z M-60-17h79v9h-78Z')}
    ${path('fff8b0','M-59-16h16v5h-16Zm55 0h20v5H-4Z M-30-7h17v6h-17Z')}
    ${path('fff','M-44-40l57-2 9 5-13-2Zm-13 20 83-1 22-1-20 4Z')}
    ${dot(38,0,11,'15132c')}${dot(38,0,6,'8a98b5')}</g>`;
  const covers = [
    ['Alpine','Rush','009ed0','adffff','16427d',
      dot(165,68,33,'fffadc')+path('598cca','M0 90l24-23 20 12L102 24l30 38 13-5 41 44 34-12v78H0Z')+
      path('fff','M-9 100l32-36 19 12 60-55 31 40 13-7 46 49-47-31 2 9-25-16-5 7-16-26-9 18-1-11-28 25 8-16-37 31 3-10-14-9Z')+
      path('17509a','M0 72l19 18 20-5 54 25 86-15 42-31v99H0Z')+
      path('dafbff','M0 91q118 26 220 5v78H0Z')+pines('146889',111)+
      path('fff','M0 124l120 9-38-22 138 24v36H0Z')+
      '<g transform="translate(99 105) rotate(-18)">'+dot(11,-19,9,'192b4c')+path('ff562c','M-11-9L8-17l12 10 16 2-1 4-23-1-4-4-7 13-20-5Z')+path('192b4c','M-19 1L2 5l11 11-21 7 12 7-10 2-16-12 19-6-16-6Z')+path('ff562c','M-38 29L27 31l7-4q0 10-20 8l-46-3Z')+'</g>'],
    ['Ember','Vale','ab2449','ffab4b','5b1138',
      dot(110,78,54,'ffe480')+path('d13734','M0 86l22-9 7 18 32 12 25-18 37 18 52-26 45 16v77H0Z')+
      path('852045','M0 54l26 43 12-6 37 40 22-18V71h-7l11-34 10 32V52h6l6-24 7 25h4v40l9 15 33-12 44-52v122H0Z')+
      pines('47193f',122)+path('31142d','M0 95l84 52 26-12 29 4 81-33v69H0Z')+
      path('ff6237','M110 96q-11 2-9 17l-14 21 20-2 2-18 10 4q29 8 40-6-17 6-36-4Z')+dot(110,107,6,'2a1638')],
    ['Orbital','Drift','1e105c','8c64ec','201358',stars+
      '<g transform="rotate(-25 110 91)"><ellipse cx="110" cy="91" rx="103" ry="14" stroke="#f1c7ff" stroke-width="6" fill="none"/>'+
      dot(110,91,51,'f292bd')+path('ffcb95','M59 86a51 51 0 0 1 102 0Q112 61 59 86')+
      path('ed437a','M59 89q51 14 102-5-42 26-102 5')+path('f1c7ff','M4 90q106 25 212 0c0 24-212 24-212 0')+'</g>'+dot(167,37,10,'95faff')+dot(39,134,16,'5346af')],
    ['Tropic','Rally','fb5073','ffea83','a62844',
      dot(106,78,48,'fff6ac')+path('24bbbc','M0 93h220v80H0Z')+path('344071','M0 144l102-47h36l82 47Z')+
      many(2,i=>`<g transform="translate(${i?184:39} 103) scale(${i?-1:1} 1)">`+path('163f58','M0 0Q-12-46-5-60q-20 8-27 28-3-28 24-34-27-9-35 0 12-26 42-3 24-31 40-9-25-3-36 13 31-6 36 25Q24-58 0-61q15 15 11 28L-3-55Q-3-18 9 0Z')+'</g>')+car('ff573e')],
    ['Moonlit','Harbor','09234f','26a2ba','09234f',stars+dot(139,64,36,'fffed5')+
      path('11518c','M0 99h220v67H0Z')+many(15,i=>path('92e4ed',`M${119+i*27%30} ${100+i*3}h${30-i}l-16 2Z`))+
      path('0e2345','M0 121l79-23 38 56 103-29v47H0Z')+path('fff5bd','M45 107l8-60h14l7 57Z')+
      path('ef474e','M44 46l15-12 17 12Zm7 16 18 5 1 12-21-6Zm-4 23 25 7 1 10-26-5Z')+
      path('fefadf','M159 119l12-29v29Zm15-20v20h13Z')+path('101735','M155 121h37l-9 7h-20Z')],
    ['Bloom','Brigade','159481','c9f581','256960',many(16,i=>`<g transform="translate(${(i*57)%220} ${42+(i*37)%90})">`+many(6,j=>dot(13*Math.sin(j*1.047),13*Math.cos(j*1.047),10,i%2?'ff627d':'fffcf2'))+dot(0,0,9,'ffca44')+'</g>')],
    ['Circuit','84','361769','fc36a2','371158',stars+dot(105,75,42,'ffcb74')+many(15,i=>path('24143c',`M${15*i} 111v-${10+(i*17)%33}h15V111Z`))+car('41e5fc')],
    ['Cloud','Bound','4884f9','a1e9fd','5248ba',many(17,i=>dot(i*47%212,125+i*37%41,35,'fff'))+dot(108,63,36,'ff4154')+path('ffca58','M108 27q-39 30 0 75 39-45 0-75M91 98h34l-7 14H98Z')+path('643a61','M98 114h20l-3 13h-15Z')],
    ['Bamboo','Run','91ee80','ffe17d','156053',dot(111,83,52,'ff7a43')+many(16,i=>path('226553',`M${i*17} 152l-19 -${[144,127,108,66,46,38,25,54,47,81,99,154][i%12]}h10L${i*17+8} 152Z`))],
    ['Deep','Dive','20ece6','093272','021536',stars+many(19,i=>`<g transform="translate(${i*57%221} ${44+i*37%91})">`+path(i%2?'ffc256':'58ffff','M0 0q10-12 24 0Q10 12 0 0l-8 6V-6Z')+'</g>')],
    ['Star','Cabin','16184c','a48bf7','31226c',stars+pines('343276',87)+path('21134b','M51 110l58-57 57 57h-12v28H65v-28Z')+path('ffc251','M85 100h16v17H85Zm33 0h16v17h-16Z')],
    ['Desert','Echo','f98044','ffed83','ab2b34',dot(112,71,47,'fff6c5')+path('e76632','M0 79q120 0 220 57v45H0Z')+path('b12e39','M220 82Q130 90 0 156h220Z')]
  ];
  window.demoArt=(index,poster=false)=>{
    const k=index%covers.length;
    if(!poster&&cache[k]) return cache[k];
    const [a,b,c,d,e,scene]=covers[k];
    const svg=`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 220 220">
      <defs><linearGradient id="s" x2="0%" y2="68%"><stop stop-color="#${c}"/><stop offset="1" stop-color="#${d}"/></linearGradient>
      <linearGradient id="g" x2="0%" y2="100%"><stop offset="0.5" stop-color="#${e}" stop-opacity="0"/><stop offset="0.76" stop-color="#${e}"/></linearGradient></defs>
      <rect width="220" height="220" fill="url(#s)"/>${scene}<rect width="220" height="220" fill="url(#g)"/>
      <g font-family="Arial,sans-serif" font-style="italic" font-weight="1000" text-anchor="middle" transform="rotate(-7 110 164)" stroke="#${e}" stroke-width="6" paint-order="stroke">
      <text x="110" y="159" font-size="${a.length>6?29:34}" fill="white" letter-spacing="-1">${a.toUpperCase()}</text>
      <text x="110" y="193" font-size="${b.length>5?32:42}" fill="#fff49e" letter-spacing="-2">${b.toUpperCase()}</text></g></svg>`;
    if(poster)return 'data:image/svg+xml,'+encodeURIComponent(svg.slice(0,svg.lastIndexOf('<g font-family'))+'</svg>');
    return cache[k]='data:image/svg+xml,'+encodeURIComponent(svg);
  };
})();

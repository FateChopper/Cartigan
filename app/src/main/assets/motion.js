// Cartigan's two surfaces keep a single clock. No sound is played from this module.
(() => {
  "use strict";
  const launches = ["Magnetic","Slingshot","Warp","Shuffle"];
  const transitions = ["Drift","Unfold","Zoom","Ripple","Fan","Flipbook","Postcard","Glide","Off"];
  const boots = ["Orbit","Cascade","Bloom","Fold","Aurora","Ripple","Comet","Pixel",
    "First Light","Starmap","Jump Drive","Supernova","Eclipse","Satellite","Cloudlift","Prism","Tidepool","Daytrip","Night train","Twin light","Sea glass","First click","Shuffle","Off"];
  const duration=1800, accent="var(--accent,#008773)",ink="var(--ink,#34494e)",paper="var(--panel,#fbfdfd)";
  const colors=[accent,"#f6ad45","#ef7f8c","#5fbdd3"];
  const repeat=(n,f)=>Array.from({length:n},(_,i)=>f(i)).join("");
  const reduced=matchMedia("(prefers-reduced-motion:reduce)");
  const still=()=>document.hidden||reduced.matches||!Element.prototype.animate;
  let skip,changePosition;
  const smooth="cubic-bezier(.25,.73,.24,1)";
  const star='<path d="M0 -9 Q1 -1 8 0 Q1 1 0 9 Q-1 1 -8 0 Q-1 -1 0 -9"/>';
  // Local units use a centered 500-unit canvas. The separately drawn hinge
  // stitches use viewport coordinates so they meet even on asymmetric screens.
  function ornament(type,lower){
    const n=[9,15,12,8,7,5,8,16,13,9,24,16,3,3][type];
    return repeat(n,i=>{
      const a=i/n, c=colors[i%4], radius=lower?154:145;
      let frame='rotate('+360*a+')', shape='', paint=c;
      switch(type){
        case 0:shape='<circle cy="-'+(radius+14*(i%2))+'" r="'+(4+i%4*2)+'"/>';break;
        case 1:
          frame='translate('+((i%9-4)*54)+' '+(i<9?-188:121)+')';
          shape='<rect x="-5" y="-25" width="10" height="'+(16+(i*23)%43)+'" rx="5"/>';break;
        case 2:shape='<path d="M0 -106Q-39 -157 0 -190Q39 -157 0 -106"/>';break;
        case 3:shape='<path d="M-36 -114L8 -177L36 -114Z"/><path fill="'+ink+'" opacity=".25" d="M-36 -114L8 -177L-6 -114Z"/>';break;
        case 4:
          frame='translate(0 '+(17*i-45)+')';
          shape='<path stroke="'+c+'" stroke-width="13" fill="none" stroke-linecap="round" d="M-460 40 C-170 -246 73 255 460 -88"/>';break;
        case 5:frame='';shape='<circle r="'+(93+i*26)+'" fill="none" stroke="'+c+'" stroke-width="'+(6-i)+'"/>';break;
        case 6:shape='<path d="M-14 -152Q-19 -46 86 -97Q-4 -74 4 -149Z"/><circle cx="-5" cy="-150" r="9"/>';break;
        case 7:
          frame='translate('+((i%8-3.5)*42)+' '+(i<8?-133:136)+')';
          shape='<rect x="-15" y="-15" width="30" height="30" rx="6"/>';break;
        case 8:
          frame='rotate('+(-78+i*13)+')';
          shape='<rect x="-4" y="-175" width="8" height="'+(i%2?28:45)+'" rx="4"/>';break;
        case 9:
          frame='translate('+(-240+i*60)+' '+(-90+(i*77)%165)+')';
          shape=star+(i===8?'':'<path stroke="'+accent+'" fill="none" stroke-width="2" stroke-dasharray="2 5" d="M0 0L60 '+(77-(((i*77)%165+77)>=165?165:0))+'"/>');break;
        case 10:shape='<path d="M0 -82L-4 -235L3 -210Z"/>';break;
        case 11:frame+=' translate(0 -'+(138+(i%3)*24)+') scale('+(1+i%3*.45)+')';shape=star;break;
        case 12:frame='';shape='<circle cx="'+(i*9)+'" r="'+(122+i*8)+'" fill="none" stroke="'+c+'" stroke-width="'+(23-i*8)+'"/>';break;
        case 13:frame='rotate('+(60*i-25)+')';shape='<ellipse rx="211" ry="92" fill="none" stroke="'+c+'" stroke-width="3"/><circle cx="-211" r="9"/>';break;
      }
      return '<g transform="'+frame+'"><g class="bit" fill="'+paint+'">'+shape+'</g></g>';
    });
  }
  // Illustrated travel scenes. Only the outer SVG groups move, so the
  // layered scenery shares the same start, skip and late-attachment clock.
  const skies={
    Cloudlift:['#78c8ff','#d6f5ff','#85dfdc','#174d78','#0078b4'],
    Prism:['#493e9f','#201e53','#313c7c','#fff','#ffd276'],
    Daytrip:['#81d8f6','#fff4d6','#ffc8d9','#183e58','#e85365'],
    'Night train':['#16264f','#b884b0','#232451','#fff3cb','#ffce6a'],
    Tidepool:['#006d83','#023859','#10193f','#dcfdff','#5df4ec']
  };
  // The viaduct stays above the hinge. The matching ticket is punched below.
  // Shared viewBox coordinates keep the train and foliage clear of the mark.
  const rail=name=>name==='Daytrip'||name==='Night train';
  function railway(night,lower){
    const iron=night?'#24234f':'#25546c', red=night?'#bd375c':'#eb464b';
    const glass=night?'#ffdd87':'#356481', petals=night?'#f083a9':'#ffa1c2';
    const disk=night?'#fff3c6':'#ffe590', peaks=night?'#706295':'#86c5d6';
    const flower=`<g fill="${petals}">${repeat(5,i=>`<path transform="rotate(${i*72})" d="M0 0Q-10-12 -3-15L0-12L3-15Q10-12 0 0Z"/>`)}<circle r="3" fill="#ffefb7"/></g>`;
    const bloom=repeat(17,i=>`<g transform="translate(${(i%2?-1:1)*(143+(i*103+i*i*27)%(lower?149:292))} ${-202+((i*97)%349)}) scale(${.4+(i%3)*.24})">${flower}</g>`);
    const stars=repeat(24,i=>`<circle cx="${(i*257+i*i*13)%798-399}" cy="${-230+(i*41)%234}" r="${1.2+i%3*.8}" fill="#fff9ca"/>`);
    const sky=`<g class="skyline">${night?stars:''}
      <g transform="translate(${night?-237:239} -135)" fill="${disk}"><circle r="100" opacity=".12"/><circle r="73" opacity=".23"/><circle r="51"/></g>
      ${night?'<path class="meteor" stroke="#fff9dc" fill="none" stroke-linecap="round" stroke-width="4" d="M200-159l62-27"/>':'<path fill="none" stroke="#427690" stroke-width="4" stroke-linecap="round" d="M-227-138q9-3 15 6q2-10 16-9 M-179-169q7-2 12 5q3-8 12-7"/>'}
      <g stroke="#fff" opacity=".54" stroke-width="7" stroke-linecap="round"><path d="M-390-108h210M-325-93h93M172-106h157M246-91h201"/></g></g>`;
    const mountain=(x,y,s)=>`<g transform="translate(${x} ${y}) scale(${s})">
      <path fill="${peaks}" d="M-287 246Q-96 109-19 0H18Q101 111 293 246Z"/>
      <path fill="${iron}" opacity=".27" d="M0 5L18 0Q101 111 293 246H45L80 189L29 110L50 123Z"/>
      <path fill="${night?'#ffd3df':'#fffdfb'}" d="M-93 84Q-50 43-19 0H18Q51 43 103 91L47 62L60 91L2 46L-26 68L-20 43Z"/></g>`;
    const ridge=`<g class="ridge" transform="translate(0 ${lower?95:0})">${mountain(-279,-65,1.06)}${mountain(256,0,.82)}
      <path fill="${night?'#4b457c':'#6da6a7'}" d="M-880-26Q-633-135-266 90Q-214 132-80 119T180 112Q437-49 594 12L880 22V380H-880Z"/>
      <path fill="${night?'#333060':'#397e82'}" d="M-880 97Q-530-48-296 116Q-226 161-22 151T315 123Q505 43 880 84V330H-880Z"/>
      ${repeat(20,i=>`<path fill="${iron}" d="M-17 0L0 -${45+(i*33)%58}L17 0Z" transform="translate(${(i%2?-1:1)*(197+Math.floor(i/2)*24)} 186)"/>`)}</g>`;
    const glow=`<radialGradient id="lantern-glow"><stop stop-color="#ffe584"/><stop offset="1" stop-color="#ffa453" stop-opacity="0"/></radialGradient>`;
    const breeze=night?`<g class="drifting">${repeat(15,i=>`<circle cx="${(i%2?-1:1)*(128+(i*37)%219)}" cy="${-179+i*27}" r="${2+i%3}" fill="#ffdf94"/>`)}</g>`:`<g class="drifting">${bloom}</g>`;
    const lantern=(x,y)=>`<g transform="translate(${x} ${y})"><g class="pendant">
      <path stroke="${iron}" stroke-width="5" d="M0 -240V50"/>
      <circle r="82" fill="url(#lantern-glow)" opacity=".63"/>
      <rect x="-15" y="-42" width="30" height="84" rx="5" fill="${iron}"/>
      <rect x="-30" y="-34" width="60" height="68" rx="24" fill="#fb735a"/>
      <ellipse rx="18" ry="34" fill="#ffbe58"/><ellipse rx="7" ry="34" fill="#fff1a0"/>
      <path stroke="#9c353e" opacity=".52" stroke-width="3" d="M-28-13H28M-28 13H28M-30 0H30"/>
      <path fill="#ed5263" d="M-4 45H4L8 68H-8Z"/></g></g>`;
    if(lower){
      const ticket=`<g class="ticket"><path fill="#fff4d6" stroke="${iron}" stroke-width="4" d="M-182-73H182V-15a15 15 0 0 0 0 30V73H-182V15a15 15 0 0 0 0-30Z"/>
        <path stroke="${red}" fill="none" stroke-width="4" d="M-170-31V-61H170V-31M-170 31V61H170V31"/>
        <path stroke="${iron}" stroke-dasharray="5 5" stroke-width="3" d="M-134-70V70M134-70V70"/>
        <g fill="${red}">${repeat(2,i=>`<g transform="translate(${i?99:-99} 0)"><path d="M-19 0L0-19L19 0L0 19Z"/><circle r="7" fill="#fff4d6"/></g>`)}</g>
        <g stroke="${iron}" stroke-width="4" stroke-linecap="round"><path d="M-115-36H-75M-115 36H-75M75-36H115M75 36H115"/></g></g>`;
      return glow+ridge+(night?lantern(-199,-145)+lantern(194,-121):'')+breeze+ticket;
    }
    const car=`<rect x="-86" y="-61" width="172" height="12" rx="5" fill="#445263"/>
      <rect x="-88" y="-56" width="176" height="56" rx="11" fill="${red}"/>
      <rect x="-88" y="-47" width="176" height="30" rx="3" fill="#fff0cd"/>
      ${repeat(6,i=>`<rect x="${-81+i*28}" y="-43" width="22" height="22" rx="4" fill="${glass}"/>`)}
      <path fill="#f7ac56" d="M-88-13H88V-9H-88Z"/>
      <path stroke="${iron}" stroke-width="7" d="M-77-1H77"/>
      <g fill="${iron}">${repeat(4,i=>`<circle cx="${[-68,-49,49,68][i]}" cy="3" r="8"/>`)}</g>`;
    const train=`<g transform="translate(0 174) scale(${night?-1:1} 1)"><g class="express">
      <path stroke="${iron}" stroke-width="9" d="M-22-8H22"/><g transform="translate(-92 0)">${car}</g><g transform="translate(92 0)">${car}</g>
      <path fill="none" stroke="${iron}" stroke-width="4" d="M54-60L72-65H94"/>
      ${night?'<path d="M180-20L387-60V6L180-11Z" fill="#ffec95" opacity=".29"/><circle cx="182" cy="-15" r="49" fill="url(#lantern-glow)"/>':''}
      <circle cx="180" cy="-15" r="5" fill="#fff6c7"/></g></g>`;
    const bridge=`<g fill="${iron}"><rect x="-850" y="185" width="1700" height="14"/>
      ${repeat(14,i=>`<path transform="translate(${i*108-756} 196)" d="M0 0H108V85H100V54C100-5 8-5 8 54V85H0Z"/>`)}
      <path stroke="#ffcc82" stroke-width="3" d="M-850 193H850"/></g>`;
    return glow+sky+ridge+bridge+train+breeze;
  }
  function journey(panel,animate,night,lower){
    const travel=(target,from,to,ms=duration,easing='linear')=>animate(target,[{transform:from},{transform:to}],ms,0,easing);
    if(!lower){
      travel('.skyline','translate(28px,12px)','translate(-24px,-14px)',duration,smooth);
      travel('.express','translateX(-593px)','translateX(566px)');
      if(night)animate('.meteor',[
        {opacity:0,transform:'translate(156px,-69px) scale(.18)'},
        {opacity:1,transform:'none',offset:.54},
        {opacity:0,transform:'translate(-114px,50px) scale(.25)'}
      ],810,216,'ease-in-out');
    }else{
      animate('.ticket',[{opacity:0,transform:'translateX(-212px) rotate(-9deg)'},{opacity:1,transform:'translateX(11px) rotate(2deg)',offset:.73},{opacity:1,transform:'none'}],546,172);
      panel.querySelectorAll('.pendant').forEach((pendant,i)=>{
        travel(pendant,'rotate('+(i?8:-7)+'deg)','rotate('+(i?-4:5)+'deg)',duration,'ease-in-out');
        pendant.style.transformOrigin='50% 0%';
      });
    }
    travel('.drifting',night?'translate(38px,66px)':'translate(-59px,-72px)',night?'translate(-10px,-55px)':'translate(48px,51px)');
  }

  function scenery(name,lower){
    const side=lower?-1:1;
    if(name==='Cloudlift'){
      const bank=(x,y,k)=>`<g transform="translate(${x} ${y}) scale(${k})">
        <path fill="#abd8f7" d="M-149 3a24 24 0 0 1 28-24q12-45 56-38a59 59 0 0 1 108 6q27-15 48 13a36 36 0 0 1 35 62h-251a23 23 0 0 1-24-19Z"/>
        <path fill="#fff" d="M-149 0q2-27 35-27a46 46 0 0 1 54-35a60 60 0 0 1 110 13q31-12 48 20q36-1 42 23q-1 16-25 16h-245q-18 0-19-10Z"/>
        <path fill="#fff" d="M-83 31h166v5H-83Zm-52 0h37v5h-37Z"/></g>`;
      const balloon=`<g stroke="#974422" stroke-width="3"><path fill="none" d="M-14 28l5 29h18l5-29"/>
        <path fill="#ef9e3a" d="M-12 50h24l-2 14h-20Z"/></g>
        <path fill="#f6644d" d="M-12 38C-110-67 110-67 12 38Z"/>
        <path fill="#fff9dc" d="M-8 38C-66-67 66-67 8 38Z"/>
        <path fill="#ffa935" d="M-4 38C-28-67 28-67 4 38Z"/>
        <path fill="#fff" opacity=".5" d="M-31-10q3-17 19-20q-12 8-13 20Z"/>`;
      return `<g class="far" opacity=".6">${bank(-298,-126,.88)}${bank(370,-95,1.4)}${bank(196,lower?62:117,.66)}</g>
        <g class="near"><path stroke="#2976b9" stroke-width="3" fill="none" stroke-linecap="round" d="M-141-153q9-2 14 6q3-8 13-8 M-122-164q5-1 8 3q3-5 8-4 M-156-138q5-2 8 2q3-5 8-4"/>${bank(-329,139,1.27)}${bank(320,182,1.03)}${bank(194,-159,.53)}</g>
        <g transform="translate(${side*190} -77)"><g class="sail">${balloon}</g></g>
        <g transform="translate(${-side*177} 31) scale(.51)"><g class="echo">${balloon}</g></g>`;
    }
    if(name==='Prism'){
      const facets=repeat(12,i=>`<g transform="rotate(${30*i})"><path fill="${['#72f6ec','#7b87ff','#ff91ba','#ffd892'][i%4]}" d="M0-107L36-152L0-222L-36-152Z"/>
        <path fill="#fff" opacity=".38" d="M0-107L36-152L0-222Z"/><path fill="#2c2278" opacity=".35" d="M0-107L36-152L-36-152Z"/></g>`);
      return `<g class="far" opacity=".24"><g transform="scale(2.25)">${facets}</g></g>
        <g class="near">${facets}</g><g class="sail" fill="none" stroke="#fff" stroke-width="1.5" opacity=".75">
        <circle r="232" stroke-dasharray="3 9"/><circle r="103" stroke-dasharray="27 9"/></g>`;
    }
    const fish=`<path fill="#ff8164" d="M-40 0Q-16-31 22-6L42-19Q36 0 42 19L22 6Q-16 31-40 0Z"/>
      <path fill="#ffe19f" d="M-11-13Q-3 0-11 13L1 11Q10 0 1-11Z"/><circle fill="#0c3962" cx="-24" cy="-2" r="3"/>`;
    const foam=repeat(9,i=>`<circle cx="${(i%2?-1:1)*(142+(i*57)%240)}" cy="${-212+55*i}" r="${6+(i%3)*6}"/>`);
    return `<g class="far" fill="#5affee" opacity=".13">${repeat(6,i=>`<path transform="translate(${157*i-310} 0)" d="M0-260h58L-214 260h-41Z"/>`)}</g>
      <g class="near" stroke="#78fffa" fill="#59d8ff" fill-opacity=".19" stroke-width="2" opacity=".7">${foam}</g>
      <g transform="translate(${lower?-166:-206} -97)"><g class="sail">${fish}<g transform="translate(42 46) scale(.62)">${fish}</g></g></g>
      <g transform="translate(${lower?145:181} 114) scale(-.94 .94)"><g class="echo">${fish}</g></g>`;
  }
  function drift(panel,animate,name,lower){
    const way=lower?-1:1;
    const move=(selector,a,b)=>animate(selector,[{transform:a},{transform:b}],duration,0,'cubic-bezier(.16,.59,.52,.96)');
    if(name==='Prism'){
      move('.far','rotate(0deg)','rotate('+(-way*37)+'deg)');
      move('.near','rotate('+(-way*88)+'deg) scale(.1)','rotate('+(way*36)+'deg) scale('+(lower?.81:1.03)+')');
      move('.sail','scale(.2)','scale(1.03)');
    }else{
      const sky=name==='Cloudlift';
      move('.far','translateX(55px)','translateX(-24px)');
      move('.near',sky?'translateX(-82px)':'translateY(116px)',sky?'translateX(48px)':'translateY(-94px)');
      move('.sail',sky?'translateY(241px) rotate(-14deg)':'translateX(95px) rotate(-18deg)',sky?'translateY(-28px) rotate(8deg)':lower?'translateX(-62px) rotate(13deg)':'translateX(-148px) rotate(13deg)');
      move('.echo',sky?'translateY(137px)':'translateX(47px)',sky?'translateY(-31px)':lower?'translateX(-69px)':'translateX(-128px)');
    }
    panel.querySelectorAll('.spark').forEach((el,i)=>{
      animate(el,[{opacity:0,transform:'scale(.14)'},{opacity:1,transform:'scale(1.2)',offset:.52},{opacity:0,transform:'scale(.36)'}],820,i*63+(lower?193:0),'ease-in-out');
    });
  }

  // Matching horizon lines on both screens. The high chime lands on the
  // travelling reflection in the illustrated cartridge. All timings share the boot clock.
  function twinLight(panel,animate,lower){
    const dark=document.documentElement.dataset.tone==='dark';
    const mint=dark?'#80f7de':'#00a78e',ink=dark?'#f4fffd':'#0e2a45';
    const end=dark?'#101b36':'#fbffff',hinge=dark?'#074752':'#c8f7ee';
    const tint=dark?'#2cdbc5':'#22c9b3',cyan=dark?'#62b8ff':'#57c7ec';
    panel.style.background='linear-gradient('+(lower?0:180)+'deg,'+end+','+hinge+')';
    const coast=repeat(3,i=>{
      const y=[156,190,211][i], sign=lower?-1:1;
      return `<g transform="scale(${i===1?-1:1} ${sign}) translate(0 ${y})">
        <path class="coast" fill="${i===1?cyan:tint}" fill-opacity="${[.09,.13,.18][i]}"
          stroke="${dark?'#75eddc':'#fff'}" stroke-opacity=".67" stroke-width="2"
          d="M-1040 -12Q-910 -93 -780 -12T-520 -12T-260 -12T0 -12T260 -12T520 -12T780 -12T1040 -12V240H-1040Z"/>
      </g>`;
    });
    const lights=repeat(10,i=>{
      const x=(i%2?1:-1)*(142+Math.floor(i/2)*25),y=23+(i*103%247)-123;
      const color=[mint,cyan,'#ffb35f',mint,'#f79495'][i%5];
      return `<g transform="translate(${x} ${y})"><g class="glint" fill="${color}">
        ${i%3===1?'<circle r="4.5"/>':star}</g></g>`;
    });
    const sign=`<g transform="translate(0 -30)">
        <g class="disc">
          <rect x="-93" y="-89" width="186" height="186" rx="48" fill="#084660" opacity=".12"/>
          <rect x="-93" y="-93" width="186" height="186" rx="48" fill="url(#tlshell)" stroke="#fff" stroke-width="3"/>
          <image class="mark" href="brand.webp" x="-83" y="-83" width="166" height="166"/>
          <path d="M-75 -56 Q-66 -79 -46 -79 H-25" fill="none" stroke="white" stroke-width="4" stroke-linecap="round"/>
        </g>
      </g>
      <text class="word" x="0" y="120" text-anchor="middle" font-family="Nunito,ui-rounded,sans-serif"
        font-size="55" font-weight="700" letter-spacing="-.035em" fill="${ink}">Cartigan</text>`;
    const cartridge=`<g transform="translate(0 11)">
      <ellipse class="penumbra" cy="128" rx="121" ry="15" fill="url(#tlshadow)"/>
      <g class="postcard">
        <rect x="-99" y="-91" width="198" height="205" rx="20" fill="#436887"/>
        <rect x="-99" y="-101" width="198" height="208" rx="20" fill="#94bec9"/>
        <rect x="-99" y="-106" width="198" height="207" rx="20" fill="url(#tlshell)" stroke="#fbffff" stroke-width="3"/>
        <path fill="#b1d5da" d="M98-79h5q4 0 4 4v28q0 4-4 4h-5z"/>
        <g fill="#71949f">${repeat(10,i=>`<rect x="${-43+9*i}" y="-98" width="5" height="12" rx="2.5" opacity=".7"/>`)}</g>
        <rect x="-88" y="-81" width="176" height="155" rx="14" fill="#668c9d"/>
        <g clip-path="url(#tlcrop)">
          <rect x="-84" y="-76" width="168" height="145" fill="url(#tlsky)"/>
          <g class="sun"><circle cy="-20" r="39" fill="#fffbe0" opacity=".23"/><circle cy="-20" r="31" fill="#fff6c4"/></g>
          <path d="M-84-49h28m-19 5h39m62-10h54m-36-6h11" stroke="#fff" stroke-width="3" stroke-linecap="round" opacity=".82"/>
          <path d="M-84-15l20-14 37 28 11-11L13 7l32-25 8 5 31-24v66H-84z" fill="#739fc6"/>
          <path d="M-84 1l28-8 18 13 22 9L32 2l13 3 39-17v52H-84Z" fill="#276991"/>
          <path d="M-84 17H84V69H-84Z" fill="url(#tlbay)"/>
          <path d="M-17 19h34m-25 4H8m-20 4H4m-10 5H9m-9 5h5" fill="none" stroke="#fff1b2" stroke-width="2.6" stroke-linecap="round"/>
          <path d="M-84 20q32-1 54 25Q-5 58 17 55Q45 49 84 11v58H-84Z" fill="#0c4668"/>
          <path d="M44 49Q40 35 51 31Q56 24 67 29q12-7 17-7v47H15Z" fill="#006969"/>
          <path d="M-84 34Q-47 29 4 69H-84Z" fill="#02a88d"/>
          <path d="M-56-44q5-3 9 2q5-7 11-6m6 12q4-3 7 1q2-3 6-4" stroke="#124163" fill="none" stroke-width="2.2" stroke-linecap="round"/>
          <path class="laminate" fill="url(#tlfoil)" d="M-129 -78H-50L-137 76H-216Z"/>
        </g>
        <path d="M-43 86h21m44 0h21" stroke="#7298a6" stroke-width="3" stroke-linecap="round"/>
        <path d="M-10 82h20L0 93Z" fill="#448496"/>
      </g>
      </g>`;
    panel.innerHTML=`<svg width="100%" height="100%" viewBox="-250 -250 500 500"
      style="display:block;overflow:visible" xmlns="http://www.w3.org/2000/svg">
      <defs>
        <radialGradient id="tlhalo"><stop stop-color="${dark?'#76ffed':'#fff'}"/><stop offset="1" stop-color="${dark?'#76ffed':'#fff'}" stop-opacity="0"/></radialGradient>
        <radialGradient id="tlshadow"><stop stop-color="#072e4c" stop-opacity=".32"/><stop offset="1" stop-color="#072e4c" stop-opacity="0"/></radialGradient>
        <linearGradient id="tlshell" x2=".45" y2="1"><stop stop-color="#fff"/><stop offset=".5" stop-color="#f3fffe"/><stop offset="1" stop-color="#c6e5e7"/></linearGradient>
        <linearGradient id="tlsky" x2="0" y2="1"><stop stop-color="#209bd7"/><stop offset=".4" stop-color="#92e7f2"/><stop offset=".65" stop-color="#fff1c1"/></linearGradient>
        <linearGradient id="tlbay" x2=".1" y2="1"><stop stop-color="#8dfaf5"/><stop offset="1" stop-color="#007990"/></linearGradient>
        <linearGradient id="tlfoil"><stop stop-color="#fff" stop-opacity="0"/><stop offset=".45" stop-color="#fff" stop-opacity=".52"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>
        <clipPath id="tlcrop"><rect x="-84" y="-76" width="168" height="145" rx="10"/></clipPath>
      </defs>
      <circle r="265" fill="url(#tlhalo)" opacity="${dark?.18:1}"/>
      ${coast}
      <g transform="translate(0 ${lower?0:-30})" fill="none" stroke="${mint}">
        ${repeat(2,()=>'<circle class="ripple" r="186" stroke-width="2"/>')}
      </g>
      ${lower?cartridge:sign}
      ${lights}
      </svg>`;
    panel.querySelectorAll('.coast').forEach((el,i)=>animate(el,[
      {transform:'translateX(-130px)',opacity:.18},{opacity:1,offset:.48},{transform:'translateX(78px)',opacity:.83}
    ],1670,i*29,'ease-out'));
    panel.querySelectorAll('.ripple').forEach((el,i)=>animate(el,[
      {opacity:0,transform:'scale(.45)'},{opacity:.48,offset:.21},{opacity:0,transform:'scale(1.18)'}
    ],652,(lower?175:419)+i*146,'ease-out'));
    if(lower){
      animate('.postcard',[
        {transform:'translateY(116px) rotate(-9deg) scale(.69)',opacity:0,easing:smooth},
        {opacity:1,offset:.23},{transform:'translateY(-8px) rotate(2deg) scale(1.04)',offset:.54,easing:'ease-in-out'},
        {opacity:1,transform:'translateY(0) rotate(0) scale(1)'}
      ],644,0,'linear');
      animate('.sun',[{transform:'translateY(37px)'},{transform:'none'}],665,130,'ease-out');
      animate('.penumbra',[{opacity:0,transform:'scaleX(.6)'},{opacity:1,transform:'scaleX(1)'}],436);
      animate('.laminate',[{transform:'translateX(-41px)'},{transform:'translateX(317px)'}],560,475,'ease-in-out');
    }else{
      animate('.disc',[
        {opacity:0,transform:'translateY(39px) scale(.62)',easing:smooth},
        {opacity:1,transform:'translateY(-4px) scale(1.038)',offset:.64,easing:'ease-in-out'},
        {opacity:1,transform:'none'}
      ],591,17,'linear');
      animate('.word',[{opacity:0,transform:'translateY(22px)'},{opacity:1,transform:'none'}],425,260);
    }
    panel.querySelectorAll('.glint').forEach((el,i)=>animate(el,[
      {transform:'translateY(26px) scale(.18)',opacity:0},
      {transform:'translateY(0) scale(1)',opacity:1,offset:.47},
      {transform:'translateY(-15px) scale(.54)',opacity:0}
    ],549,(lower?278:355)+i*57,'ease-in-out'));
  }

  // One opening clock controls both displays. The outlines meet on the
  // chime's high notes, with the final geometry taken from the 96-unit logo.
  function seaGlass(panel,animate,lower){
    const night=document.documentElement.dataset.tone==='dark';
    const aqua=night?'#84ffe2':'#008971', fill=night?'#32ceb6':'#5fe8c6';
    const ink=night?'#f4fffd':'#082744';
    const sky=night?'#0b2139':'#feffff', edge=night?'#11413f':'#cef8ec';
    panel.style.background=`linear-gradient(${lower?'0':'180'}deg,${sky},${edge})`;
    const panes=repeat(2,i=>`<g class="facet" fill="url(#sea-pane)" stroke="${aqua}" stroke-width="12">
      <rect x="-78" y="${-102+90*i}" width="156" height="66" rx="16"/>
      <path d="M-58 ${-90+90*i}h44" stroke="#fff" opacity=".81" stroke-width="4" stroke-linecap="round"/></g>`);
    const horizon=lower?-34:162;
    const waves=repeat(3,i=>`<g transform="translate(0 ${horizon+i*20})"><path class="swell"
      d="M-1150 5 Q-980 -85 -765 -5 T-385 -5 T-5 -5 T375 -5 T755 -5 T1135 -5 V380 H-1150Z"
      fill="${fill}" fill-opacity=".14" stroke="${aqua}" stroke-opacity=".37" stroke-width="2"/></g>`);
    const shards=repeat(8,i=>{
      const x=(i%2?1:-1)*(lower?47+32*(i>>1):144+26*(i>>1));
      const y=(lower?50:-84)+(i*43)%174-68;
      return `<g transform="translate(${x} ${y}) scale(${.8+i%3*.3})"><g class="sea-glint">${star}</g></g>`;
    });
    const center=lower?`<g transform="translate(0 17)" fill="none" stroke="${aqua}">
      ${repeat(3,()=>'<ellipse class="echo" rx="198" ry="63" stroke-width="3"/>')}
      <g class="gem" fill="url(#sea-pane)" stroke-width="4">
        <path d="M0-39 35-19V19L0 39-35 19V-19Z"/><path d="M-35-19 0 1 35-19 M0 1V39" stroke="#fff"/>
        <path d="M0 1 35-19V19L0 39Z" fill="${aqua}" opacity=".47" stroke="none"/>
      </g></g>`:`${panes}
      <image class="mark" href="brand.webp" x="-96" y="-120" width="192" height="192"/>
      <text class="word" x="3" y="112" text-anchor="middle" font-family="Nunito,ui-rounded,sans-serif"
        font-weight="700" font-size="43" letter-spacing="-.035em" fill="${ink}">Cartigan</text>`;
    panel.innerHTML=`<svg width="100%" height="100%" viewBox="-250 -250 500 500" style="display:block;overflow:visible"
      xmlns="http://www.w3.org/2000/svg"><defs><linearGradient id="sea-pane" x2=".55" y2="1">
        <stop stop-color="#fff"/><stop offset=".57" stop-color="${fill}"/><stop offset="1" stop-color="${aqua}"/>
      </linearGradient></defs>${waves}${center}<g fill="${aqua}">${shards}</g></svg>`;

    panel.querySelectorAll('.swell').forEach((el,i)=>animate(el,[
      {opacity:0,transform:`translateX(${i%2?220:-227}px)`},{opacity:.81,offset:.35},
      {opacity:.5,transform:`translateX(${i%2?-130:96}px)`}
    ],1620,i*54,'ease-in-out'));
    if(lower){
      animate('.gem',[
        {opacity:0,transform:'translateY(-310px) rotate(-74deg)'},{opacity:1,offset:.28},
        {transform:'translateY(0) rotate(0deg)',offset:.51,easing:'ease-out'},
        {transform:'translateY(-46px) rotate(9deg)',offset:.78},{opacity:1,transform:'translateY(-36px) rotate(0deg)'}
      ],936,0,'linear');
      panel.querySelectorAll('.echo').forEach((ring,i)=>animate(ring,[
        {transform:'scale(.08)',opacity:.88},{transform:'scale(1)',opacity:0}
      ],770,480+i*110));
    }else{
      panel.querySelectorAll('.facet').forEach((el,i)=>animate(el,[
        {opacity:0,transform:`translate(${i?156:-156}px,${i?76:-76}px) rotate(${i?35:-35}deg)`},
        {opacity:1,offset:.24},{transform:'none',opacity:1,offset:.74},{opacity:0,transform:'none'}
      ],648,0,'linear'));
      animate('.mark',[{opacity:0},{opacity:1}],155,478);
      animate('.word',[{opacity:0,transform:'translateY(16px)'},{opacity:1,transform:'none'}],365,451);
    }
    panel.querySelectorAll('.sea-glint').forEach((el,i)=>animate(el,[
      {opacity:0,transform:'translateY(30px) scale(.2)'},{opacity:1,offset:.43},
      {opacity:0,transform:'translateY(-26px) scale(1.4)'}
    ],533,474+47*i,'ease-in-out'));
  }


  // The cartridge passes behind the chassis. The two display lights come on
  // after contact. A single display carries the same sequence below the mark.
  function firstClick(panel,animate,lower){
    const single=panel.dataset.role==='single';
    const night=document.documentElement.dataset.tone==='dark';
    const ink=night?'#f4fffd':'#082744', blue='#132f4b';
    const sky=night?'#101e38':'#fcfbff', edge=night?'#322d57':'#e8e7ff';
    const flash=night?'#bdafff':'#7a68da';
    panel.style.background=`linear-gradient(${lower?'0':'180'}deg,${sky},${edge})`;
    const mark=lower?'':`<g transform="${single?'translate(0 -163) scale(.56)':'translate(0 -7)'}">
      <g class="ignition">
        <image class="mark" href="brand.webp" x="-96" y="-120" width="192" height="192"/>
        <text class="word" x="3" y="112" text-anchor="middle" font-family="Nunito,ui-rounded,sans-serif"
          font-weight="700" font-size="43" letter-spacing="-.035em" fill="${ink}">Cartigan</text>
      </g>
    </g>`;
    const hardware=lower||single?`<g transform="${single?'translate(0 99) scale(.66)':'translate(0 21)'}">
      <ellipse cy="156" rx="128" ry="9" fill="${blue}" opacity=".12"/>
      <g class="boot-card">
        <path d="M-41 -120V-203Q-41-212-32-212H22L41-193V-120Z" fill="#fff" stroke="${blue}" stroke-width="5"/>
        <path d="M-33-149V-197Q-33-203-27-203H18L33-188V-149Z" fill="url(#click-sky)"/>
        <circle cy="-178" r="12" fill="#fff6c4"/>
        <path d="M-33-149V-164L-12-184L14-162L33-173V-149Z" fill="#786de0"/>
        <path d="M-33-149V-167L-8-158L11-177L33-161V-149Z" fill="#363a88"/>
        ${repeat(7,i=>`<rect x="${i*9-30}" y="-142" width="6" height="14" rx="2" fill="#eab158"/>`)}
      </g>
      <g class="boot-body" stroke="${blue}" stroke-width="5" stroke-linejoin="round">
        <rect x="-146" y="-115" width="292" height="247" rx="21" fill="#adb6cd"/>
        <rect x="-146" y="-121" width="292" height="246" rx="21" fill="url(#click-shell)"/>
        <path d="M-146 15H146" stroke-width="4"/>
        <rect x="-52" y="10" width="104" height="10" rx="5" fill="#e2e7f1" stroke-width="3"/>
        <rect x="-103" y="-108" width="206" height="107" rx="8" fill="${blue}"/>
        <rect x="-50" y="32" width="100" height="82" rx="7" fill="${blue}"/>
        <g class="power-on" stroke="none">
          <rect x="-101" y="-106" width="202" height="103" rx="6" fill="url(#click-sky)"/>
          <circle cy="-54" r="29" fill="#fff2bd"/>
          <path d="M-101-9V-42L-72-60L-54-48L-20-74L36-30L64-57L101-21V-9Q101-3 95-3H-95Q-101-3-101-9" fill="#776ae1"/>
          <path d="M-101-9V-30L-46-52L-10-21L33-60L59-44L75-55L101-42V-9Q101-3 95-3H-95Q-101-3-101-9" fill="#35387a"/>
          <rect x="-48" y="34" width="96" height="78" rx="5" fill="url(#click-pad)"/>
          <circle cx="123" cy="16" r="4" fill="#00dab0"/>
        </g>
        <g stroke-width="3" fill="#61728b">
          ${repeat(2,i=>`<circle cx="${i?96:-96}" cy="${i?93:51}" r="17"/><circle cx="${i?96:-96}" cy="${i?91:49}" r="12" fill="${blue}"/>`)}
          <path d="M-102 75h12v11h11v12h-11v11h-12v-11h-11V86h11Z"/>
          ${repeat(4,i=>`<circle cx="${[96,113,96,79][i]}" cy="${[33,50,67,50][i]}" r="6.5" fill="${['#63a7ff','#6beac1','#fc8b91','#ffdd71'][i]}"/>`)}
        </g>
      </g>
    </g>`:'';
    panel.innerHTML=`<svg width="100%" height="100%" viewBox="-250 -250 500 500" style="display:block;overflow:visible" xmlns="http://www.w3.org/2000/svg">
      <defs>
        <linearGradient id="click-shell" x2="0" y2="1"><stop stop-color="#fff"/><stop offset="1" stop-color="#e3eafa"/></linearGradient>
        <linearGradient id="click-sky" x2="0" y2="1"><stop stop-color="#9a87fd"/><stop offset=".53" stop-color="#ffacaa"/><stop offset="1" stop-color="#ffdd83"/></linearGradient>
        <linearGradient id="click-pad" x2=".3" y2="1"><stop stop-color="#e1fbff"/><stop offset="1" stop-color="#8bb7ff"/></linearGradient>
      </defs>
      <g fill="none" stroke="${flash}" stroke-width="2">${repeat(3,()=>'<circle class="click-ring" r="222"/>')}</g>
      ${hardware}${mark}</svg>`;
    if(lower||single){
      animate('.boot-card',[
        {transform:'translateY(-62px)',opacity:0},{opacity:1,offset:.19},
        {transform:'translateY(0)',offset:.34,easing:'cubic-bezier(.43,.02,.58,.92)'},
        {opacity:1,transform:'translateY(111px)'}
      ],490,0,'linear');
      animate('.boot-body',[
        {transform:'none'},{transform:'translateY(7px)',offset:.25},{transform:'none'}
      ],217,484,'ease-in-out');
      animate('.power-on',[{opacity:0},{opacity:1}],238,534);
    }
    if(!lower)animate('.ignition',[
      {opacity:.11,transform:'scale(.8)'},{opacity:.24,transform:'scale(.85)',offset:.52},
      {opacity:1,transform:'scale(1.055)',offset:.77},{opacity:1,transform:'none'}
    ],930,0,'ease-in-out');
    panel.querySelectorAll('.click-ring').forEach((el,i)=>animate(el,[
      {opacity:0,transform:'scale(.3)'},{opacity:.51,offset:.34},
      {opacity:0,transform:'scale(1.36)'}
    ],830,491+i*90));
  }


  const specialOpenings={'Twin light':twinLight,'Sea glass':seaGlass,'First click':firstClick};

  function boot(name='Bloom',started=Date.now(),role='single',onPointerSkip){
    skip?.();
    if(name==='Off'||still()||Date.now()-started>=duration)return Promise.resolve();
    const type=name==='Shuffle'?Math.abs(Math.trunc(started))%(boots.length-2):Math.max(0,boots.indexOf(name));
    return new Promise(resolve=>{
      const panel=document.createElement('div');
      panel.dataset.opening=String(started);
      panel.setAttribute('aria-hidden','true');
      panel.style.cssText='position:fixed;inset:0;z-index:2147483646;overflow:hidden;isolation:isolate;touch-action:none;background:var(--bg,#e8f0f1)';
      const handle=()=>{finish();onPointerSkip?.();};
      const timer=setTimeout(finish,Math.max(0,duration+175-(Date.now()-started)));
      let finished=false,actions=[];
      function finish(){
        if(finished)return;
        finished=true;
        clearTimeout(timer);
        document.removeEventListener('visibilitychange',finish);
        reduced.removeEventListener?.('change',finish);
        for(const anim of actions){anim.onfinish=null;anim.cancel();}
        panel.remove();
        if(skip===finish){skip=undefined;changePosition=undefined;}
        resolve();
      }
      function draw(next){
        if(finished||panel.dataset.role===next)return;
        const lower=next==='lower';
        panel.dataset.role=next;
        for(const anim of actions){anim.onfinish=null;anim.cancel();}
        actions=[];
        const scene=boots[type],palette=skies[scene];
        const thread=palette?palette[4]:accent;
        const tint=palette?palette[3]:ink;
        const opening=specialOpenings[scene];
        if(!opening){
          if(palette){
            const [top,hinge,bottom]=palette;
            panel.style.background=lower?'linear-gradient('+hinge+','+bottom+')':'linear-gradient('+top+','+hinge+')';
          }
          const art=rail(scene)?railway(scene==='Night train',lower):palette?
            scenery(scene,lower)+'<g fill="'+tint+'">'+repeat(11,i=>'<g transform="translate('+((i%2?-1:1)*(125+(i*29)%200))+' '+(-186+(i*73)%362)+')"><g class="spark">'+star+'</g></g>')+'</g>':
            '<circle r="246" fill="url(#ballGlow)"/><g class="petals" opacity=".74">'+ornament(type,lower)+'</g>';
          const outline=scene==='Prism'||scene==='Night train'?' paint-order="stroke fill" stroke="#201e53" stroke-width="6" stroke-linejoin="round"':'';
          // Keep the only brand image above the hinge. The lower motif fits
          // inside the railway ticket and shares every opening's entrance cue.
          const bobbin=lower?
            `<g class="spool">
              <defs><linearGradient id="hinge-glass" x2=".35" y2="1">
                <stop stop-color="#defff6"/><stop offset="1" stop-color="#51d4bc"/>
              </linearGradient></defs>
              <g fill="#f4fffc" stroke="#135950" stroke-width="4">
                <rect x="-54" y="-50" width="108" height="46" rx="12"/>
                <rect x="-36" y="4" width="72" height="46" rx="12"/>
              </g>
              <g fill="url(#hinge-glass)">
                <rect x="-46" y="-42" width="92" height="30" rx="6"/>
                <rect x="-28" y="12" width="56" height="30" rx="6"/>
              </g>
              <path fill="#007f71" d="M-46-23Q-28-38 1-27T46-33V-18Q46-12 40-12H-40Q-46-12-46-18ZM-28 29Q-15 17 2 24T28 22V36Q28 42 22 42H-22Q-28 42-28 36Z"/>
              <rect x="-41" y="-5" width="82" height="10" rx="5" fill="#135950"/>
              <path stroke="#73efd4" stroke-width="4" stroke-linecap="round" d="M-29 0H15"/>
              <circle cx="28" r="3" fill="#ffcf66"/>
            </g>`:
            '<g class="spool"><image class="mark" href="brand.webp" x="-86" y="-110" width="172" height="172" preserveAspectRatio="xMidYMid meet"/><text class="word"'+outline+' text-anchor="middle" x="3" y="99" font-family="Nunito,ui-rounded,sans-serif" font-weight="700" font-size="43" letter-spacing="-.035em" fill="'+tint+'">Cartigan</text></g>';
          const track=rail(scene)?(lower?'M0 -280V-72':'M0 202V287'):lower?'M0 -270V-116Q0 -77 -67 -63Q-148 -43 -138 8Q-130 78 -24 78Q106 78 137 147Q173 216 282 214':'M-62 -10C-246 11 -91 151 -29 157Q0 160 0 201V286';
          panel.innerHTML='<svg width="100%" height="100%" viewBox="-250 -250 500 500" preserveAspectRatio="xMidYMid meet" style="display:block;overflow:visible" xmlns="http://www.w3.org/2000/svg">'+
            '<defs><radialGradient id="ballGlow"><stop stop-color="'+paper+'"/><stop offset="1" stop-color="'+paper+'" stop-opacity="0"/></radialGradient></defs>'+
            art+
            '<path class="thread" d="'+track+'" fill="none" stroke="'+thread+'" stroke-width="5" stroke-linecap="round" pathLength="1" stroke-dasharray="1"/>'+
            '<g fill="'+paper+'"><path class="stitch" d="'+track+'" fill="none" stroke="'+paper+'" stroke-width="2" stroke-dasharray="2 7" stroke-linecap="round"/></g>'+
            (palette?'':'<circle r="'+(lower?94:135)+'" fill="url(#ballGlow)"/>')+bobbin+'</svg>';
        }
        function animate(el,frames,ms,delay=0,easing=smooth){
          if(typeof el==='string')el=panel.querySelector(el);
          el.style.transformBox='fill-box';el.style.transformOrigin='center';
          const anim=el.animate(frames,{duration:ms,fill:'both',delay,easing});
          actions.push(anim);return anim;
        }
        try{
          if(opening)opening(panel,animate,lower);
          else{
            if(rail(scene))journey(panel,animate,scene==='Night train',lower);
            else if(palette)drift(panel,animate,scene,lower);
            else{
              const delay=lower?300:20;
              const from=['rotate(-104deg)','translateY(-135px)','rotate(-33deg) scale(.29)','rotate(65deg) scaleY(.1)','translateX(-247px)','scale(.12)','rotate(-132deg)','scale(.02) rotate(90deg)','translateY(100px)','scale(.36)','scale(.22)','rotate(-43deg) scale(.2)','translateX(-198px)','rotate(123deg)'][type];
              const to=['rotate(50deg)','translateY(174px)','rotate(23deg) scale(1.16)','rotate(-25deg)','translateX(175px)','scale(1.65)','rotate(64deg)','scale(.6)','translateY(-55px)','scale(1.14)','scale(2.2)','scale(1.5)','translateX(120px)','rotate(-65deg)'][type];
              panel.querySelectorAll('.bit').forEach((el,i)=>{
                animate(el,[{transform:from,opacity:.04},{transform:'none',opacity:type===4?.37:.92,offset:.51},{transform:to,opacity:0}],1020,delay+(i*37)%194,'ease-in-out');
              });
            }
            animate('.spool',[{transform:lower?'translateY(-97px) rotate(-65deg) scale(.46)':'translateY(-15px) scale(.86)',opacity:lower?0:.86},{transform:'scale(1.055)',opacity:1,offset:.66},{transform:'none',opacity:1}],550,lower?523:0);
            animate('.thread',[{strokeDashoffset:1},{strokeDashoffset:0}],lower?646:425,lower?480:95,'linear');
            animate('.stitch',[{opacity:0},{opacity:1}],280,lower?863:490);
          }
          // Matching edges move away from the hinge with a curved opaque wipe.
          const edge=k=>lower?'ellipse(116% '+k+'% at 50% 100%)':'ellipse(116% '+k+'% at 50% 0%)';
          const wipe=animate(panel,[{clipPath:edge(120)},{clipPath:edge(0)}],578,1222,'cubic-bezier(.42,0,.23,1)');
          wipe.onfinish=finish;
          const elapsed=Math.max(0,Date.now()-started);
          for(const a of actions)a.currentTime=elapsed;
        }catch(err){console.warn('Opening skipped',err);finish();}
      }
      panel.addEventListener('pointerdown',handle,{once:true});
      document.addEventListener('visibilitychange',finish);
      reduced.addEventListener?.('change',finish);
      skip=finish;changePosition=draw;
      document.body.append(panel);draw(role);
    });
  }
  // Single-screen fallback. Keep Home mounted and move the focused item only.
  function launch({style}={}){
    if(still())return Promise.resolve();
    const el=document.querySelector('.ld-hero .ld-model, .ld-slot.chosen .ld-model')||document.querySelector('.ld-slot.chosen .ld-cart');
    if(!el)return Promise.resolve();
    const travel=innerHeight-el.getBoundingClientRect().top+32;
    const duration=style==='Warp'?610:style==='Slingshot'?975:830;
    return new Promise(resolve=>{
      const from=getComputedStyle(el).transform;
      const a=el.animate([{transform:from},{transform:'none',offset:.36},{transform:'translateY('+travel+'px)',offset:.95},{transform:'translateY('+(travel+4)+'px)'}],{duration,fill:'forwards',easing:'ease-in-out'});
      let timer=setTimeout(done,duration+200);
      function done(){
        clearTimeout(timer);a.onfinish=null;
        if(skip===done)skip=undefined;
        a.cancel();resolve();
      }
      a.onfinish=done;skip=done;
    });
  }
  // A page turn lasts until its tray and any staggered accents have settled.
  const active=new Set();
  let turning=false;
  function track(animation){
    active.add(animation);
    animation.onfinish=animation.oncancel=()=>{
      active.delete(animation);
      if(!active.size)turning=false;
    };
  }
  function cancelTransition(){
    window.FolderFlight?.cancel();
    for(const anim of active){
      anim.onfinish=anim.oncancel=null;
      anim.cancel();
    }
    active.clear();
    turning=false;
  }
  document.addEventListener("visibilitychange",()=>{if(document.hidden)cancelTransition();});
  reduced.addEventListener?.("change",cancelTransition);
  function accentCards(tray,cols){
    if(!cols)return Array.from(tray.querySelectorAll("button")).slice(0,30);
    // Accent just the selected row. Use DOM order even on a partial last page.
    const tiles=Array.from(tray.children);
    const index=Math.max(0,tiles.findIndex(tile=>tile.classList.contains("chosen")));
    const first=index-index%cols;
    return tiles.slice(first,first+Math.min(cols,6));
  }
  function transition(name=transitions[0],direction=1){
    const interrupted=turning;
    cancelTransition();
    if(name==="Off" || document.documentElement?.dataset?.readStill==="1" || still())return;
    const tray=document.querySelector("#home .ld-tray")||document.getElementById("home");
    if(!tray)return;
    const backwards=[-1,"back","prev","left","close"].includes(direction);
    const across=backwards?-1:1;
    const opening=direction==="open"||direction==="back";
    const cols=Number(tray.dataset?.cols);
    turning=cols>0&&!opening;
    if(turning&&(interrupted||name==="Glide")){
      // One transform for the whole grid. A repeat or reversal needs only
      // a short directional cue, even if the previous style had a stagger.
      const distance=interrupted?3:8;
      track(tray.animate([
        {transform:"translateX("+across*distance+"%)"},
        {transform:"translateX(0%)"}
      ],{duration:interrupted?115:185,easing:smooth}));
      return;
    }
    const start={
      Drift:opening?`translateY(${18*across}px) scale(${backwards?1.04:.94})`:`translateX(${across*11}%)`,
      Unfold:`perspective(810px) rotateX(${across*24}deg) translateY(${across*14}px)`,
      Zoom:`scale(${backwards?1.14:.78})`,
      Ripple:"scale(.96)",
      Fan:"translateY("+across*8+"%) scale(.93)",
      Flipbook:"perspective(1100px) translateX("+across*11+"%) rotateY("+across*-29+"deg)"
    }[name]||"translateY(10px)";
    if(name==="Glide"){
      // Only unannotated trays (such as shelves) have following covers.
      const offset=n=>opening?"translateY("+across*n+"%)":"translateX("+across*n+"%)";
      track(tray.animate([
        {transform:offset(opening?6:10)},
        {transform:offset(0)}
      ],{duration:215,easing:smooth}));
      if(cols)return;
      const tiles=Array.from(tray.querySelectorAll(".ld-folder,.ld-slot")).slice(0,30);
      if(backwards)tiles.reverse();
      const interval=Math.min(8,48/Math.max(1,tiles.length-1));
      tiles.forEach((tile,i)=>track(tile.animate([
        {translate:opening?"0 "+across*8+"%":across*9+"% 0"},
        {translate:"0 0"}
      ],{duration:166,delay:i*interval,fill:"backwards",easing:smooth})));
    }else if(name==="Postcard"){
      // Lift the whole collection, then let it settle edge first.
      const pose=(x,y,angle,size)=>"perspective(990px) translate("+across*x+"%,"+y+"%) rotateY("+across*angle+"deg) rotateZ("+across*angle*.24+"deg) scale("+size+")";
      track(tray.animate([
        {transform:pose(13,8,-23,.77),easing:"cubic-bezier(.21,.64,.29,1)"},
        {transform:pose(-.7,-1.5,2,1.017),offset:.72,easing:"ease-out"},
        {transform:pose(0,0,0,1)}
      ],{duration:297}));
    }else track(tray.animate([{transform:start},{transform:"none"}],{duration:235,easing:"cubic-bezier(.17,.8,.22,1)"}));
    if(name==="Ripple" || name==="Unfold" || name==="Fan"){
      const cards=accentCards(tray,cols);
      if(backwards)cards.reverse();
      const interval=Math.min(10,80/Math.max(1,cards.length-1));
      cards.forEach((card,i)=>{
        // Individual scale and translate preserve each shell's own CSS transform.
        if(name==="Fan"){
          const spread=i/Math.max(1,cards.length-1)-.5;
          track(card.animate([
            {translate:-spread*75+"% 16%",rotate:spread*32+"deg",scale:".85"},
            {translate:"0 -2%",rotate:"0deg",scale:"1.02",offset:.76},
            {translate:"0 0",rotate:"0deg",scale:"1"}
          ],{duration:218,delay:Math.abs(spread)*140,easing:smooth,fill:"backwards"}));
          return;
        }
        track(card.animate([{scale:".84",translate:"0 10px"},{scale:"1",translate:"0 0"}],
          {duration:190,delay:i*interval,easing:smooth,fill:"backwards"}));
      });
    }
  }
  function focus(){
    if(turning)return;
    cancelTransition();
    if(still())return;
    const face=document.querySelector('#home .chosen .ld-file, #home .chosen .ld-cart');
    // Paired cartridges already have a CSS lift that hands off to idle tilt.
    // A second, shorter scale animation here made the shell jump twice.
    if(!face||face.matches?.('.ld-dual.ld-games[data-spin=true] .ld-grid .ld-cart'))return;
    track(face.animate([
      {translate:'0 2%',scale:'.98',easing:smooth},
      {translate:'0 -3%',scale:'1.018',offset:.54,easing:'ease-in-out'},
      {translate:'0 0',scale:'1'}
    ],{duration:168}));
  }
  // Fit a recessed lip to the actual cartridge. The travel track remains
  // monotonic, only the spring at the display edge recoils on contact.
  function seatLight(shadow,width,lower,animate){
    shadow.style.width=width+'px';
    const lip=document.createElement('div'),beam=document.createElement('i');
    lip.className='slot-lip';
    // Recessed contacts first, then a soft reflection on the chassis.
    const wash=document.createElement('b');
    wash.className='slot-wash';
    lip.append(beam);shadow.append(wash,lip);
    animate(wash,[
      {opacity:0,transform:'scale(.4,.12)'},
      {opacity:0,transform:'scale(.4,.12)',offset:.46,easing:'ease-out'},
      {opacity:.57,transform:'scale(1,.52)',offset:.69},
      {opacity:.35,transform:'scale(1,.48)',offset:.88,easing:'ease-in'},
      {opacity:1,transform:'scale(1.14,1)',offset:.955,easing:'ease-out'},
      {opacity:.56,transform:'scale(1.18,.64)'}
    ]);
    const push=lower?-1:1;
    animate(lip,[
      {transform:'scaleX(.25)',opacity:0,offset:0},
      {transform:'scaleX(.25)',opacity:0,offset:.18,easing:'ease-out'},
      {transform:'scaleX(1)',opacity:1,offset:.42},
      {transform:'translateY(0)',opacity:1,offset:.895,easing:'ease-in'},
      {transform:'translateY('+(push*28)+'%)',opacity:1,offset:.955,easing:'ease-out'},
      {transform:'translateY(0)',opacity:1}
    ]);
    animate(beam,[
      {opacity:0,transform:'scaleX(.06)'},{opacity:0,transform:'scaleX(.06)',offset:.46},
      {opacity:.53,transform:'scaleX(.22)',offset:.7},
      {opacity:.66,transform:'scaleX(.31)',offset:.9},
      {opacity:1,transform:'scaleX(.38)',offset:.95,easing:'ease-out'},
      {opacity:.72,transform:'scaleX(1)'}
    ]);
  }
  window.Motion={seatLight,boot,boots,launch,launches,transitions,transition,focus,clear:cancelTransition,position:role=>changePosition?.(role),skip:()=>{cancelTransition();skip?.();}};
})();

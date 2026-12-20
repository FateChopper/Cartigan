// A single printed sleeve and one reusable turntable. A track change swaps ink only.
(() => {
  'use strict';
  const palettes=[
    ['#54cfc2','#fff2bf','#548bb0','#007871','#ffd66d'],
    ['#51b4f8','#fff0c9','#6e83c0','#197a95','#ffe386'],
    ['#fc93b9','#fff4d0','#aa80aa','#a84671','#fff4ad'],
    ['#3c5587','#acede1','#42578c','#223c64','#f9fff6'],
    ['#ffab49','#fff8b9','#be7559','#28786b','#fff6ba'],
    ['#2c3769','#9b99ca','#4a5587','#262e54','#fff0c4'],
    ['#989bec','#effff5','#6b79b7','#275e7e','#ffd3b2'],
    ['#5bc3ac','#fff6bf','#408e87','#125e58','#ffdf82'],
    ['#7cbfd3','#ffe4e9','#9f93b4','#576f92','#fff2b9'],
    ['#4c418a','#fd9caf','#7a5795','#353362','#ffe795'],
    ['#81acbf','#d6efcb','#567a98','#236b70','#ffeb9e'],
    ['#132c62','#79c2d4','#385381','#142f54','#f6fbd8'],
    ['#eb6c86','#ffd289','#ad5787','#4e437a','#fff796'],
    ['#e57a63','#ffe7b2','#b0626e','#574760','#fff8cb'],
    ['#ff9bb1','#ffe4d0','#9c85b0','#3c8081','#fff7c5'],
    ['#222358','#bb84ad','#595585','#1d3158','#ffda91'],
    ['#57dcc3','#fff3d7','#42a296','#0a6c70','#ffca79'],
    ['#8abdeb','#fff1bd','#8e99bf','#536ba3','#fff4d1'],
    ['#3fbdc7','#fff1c8','#69d5ba','#145372','#ffaf68'],
    ['#101e50','#9392d5','#474888','#162451','#fff3bc'],
    ['#6bd7c7','#fff8d4','#54b0b9','#0a6469','#ffb876'],
    ['#283a6e','#e9a6b8','#4b5a95','#1b2448','#ffd98a']
  ];
  const names=['Harbor Lights','Tidepool','Petal Post','Polar Lights','Citrus Circuit','Quiet Orbit',
    'Glass Garden','Bamboo Rain','Pearl Waltz','Neon Ferry','Rainy Patio','Lunar Glass',
    'Pixel Relay','Amber Hours','Spring Ticket','Last Train','Mint Sunrise','Dewdrop Lane','Seafoam Steps','Firefly Hill','Windbell Bay','Window Seat'];
  const repeat=(n,draw)=>Array.from({length:n},(_,i)=>draw(i)).join('');
  let serial=0;
  // Small print series share the rail sleeve's paper, sun, ink and die cut.
  function landscape(n){
    const coast=()=>'<path fill="var(--rec-peak)" d="M0 192L87 145L129 178L206 159L282 170L360 142V360H0Z"/><path fill="var(--rec-pine)" d="M0 204H360V360H0Z"/>'+
      repeat(15,i=>'<path stroke="var(--rec-haze)" opacity=".55" stroke-width="3" d="M'+(207+28*Math.sin(i*12))+' '+(214+9*i)+'h'+(18+i*4)+'"/>')+
      '<path fill="#fffcea" d="M90 85H116L130 220H76Z"/><path fill="#dc6451" d="M84 84L103 60L122 84ZM88 115H119L122 138H85ZM82 166H124L127 192H79Z"/><path fill="var(--rec-pine)" d="M89 87H117V105H89ZM0 186L132 212L203 245H0Z"/><path fill="#fff8e5" d="M166 236L205 185V236ZM210 201L233 236H210ZM158 242H242L228 254H176Z"/>';
    const bloom=()=>'<path fill="var(--rec-peak)" d="M0 193Q115 105 210 186T360 189V360H0Z"/><path fill="var(--rec-pine)" d="M0 231Q117 159 214 238L360 192V360H0Z"/>'+
      repeat(8,i=>'<g transform="translate('+(26+i*44)+' '+(183+78*Math.sin(i*5))+') rotate('+(i*19)+')">'+repeat(5,j=>'<ellipse fill="'+(i%2?'#ffebdd':'#ffc6b2')+'" cy="-27" rx="18" ry="29" transform="rotate('+(j*72)+')"/>')+'<circle r="14" fill="var(--rec-sun)"/></g>');
    const orbit=()=>repeat(17,i=>'<circle fill="#fff" cx="'+(21+(i*91)%310)+'" cy="'+(28+(i*37)%181)+'" r="'+(i%3+1)+'"/>')+
      '<g transform="rotate(-23 118 176)"><ellipse cx="118" cy="176" rx="143" ry="30" stroke="var(--rec-sun)" stroke-width="9" fill="none"/><circle cx="118" cy="176" r="79" fill="var(--rec-peak)"/><path d="M39 176a79 79 0 0 1 158 0Q116 144 39 176" fill="var(--rec-haze)"/><path d="M-25 176a143 30 0 0 0 286 0" stroke="var(--rec-sun)" stroke-width="9" fill="none"/></g><path d="M0 304Q195 215 360 284V360H0Z" fill="var(--rec-pine)"/>';
    const city=()=>repeat(12,i=>'<g transform="translate('+(i*31)+' '+(87+i*67%113)+')"><path fill="var(--rec-peak)" d="M0 0H29V200H0Z"/><path stroke="var(--rec-sun)" stroke-dasharray="6 9" stroke-width="4" d="M8 9V140M20 23V140"/></g>')+
      '<path fill="var(--rec-pine)" d="M0 233H360V360H0Z"/><g stroke="var(--rec-haze)" stroke-width="2" opacity=".7">'+repeat(12,i=>'<path d="M166 233L'+(i*65-180)+' 360M0 '+(233+i*i)+'h360"/>')+'</g>';
    const morning=()=>'<path fill="var(--rec-peak)" d="M0 142Q110 240 190 179T360 146V360H0Z"/>'+
      '<path fill="#fcf2ce" d="M0 184Q67 124 180 183T360 160V360H0Z"/>'+
      '<path fill="var(--rec-pine)" d="M0 202Q70 118 172 196T360 180V360H0Z"/>'+
      '<path fill="var(--rec-sky)" d="M264 220Q160 243 237 270T213 360H47Q178 306 152 271T264 220"/>'+
      repeat(7,i=>'<path stroke="#fff5cf" stroke-linecap="round" stroke-width="4" d="M'+(188+14*Math.sin(i))+' '+(262+i*13)+'h'+(9+i*2)+'"/>')+
      '<g transform="translate(101 35)"><path fill="var(--rec-sun)" d="M0 102C-97 4 60-48 64 33Q68 61 28 102Z"/>'+
      '<path fill="#ff9474" d="M0 102C-50-23 78-32 28 102Z"/><path fill="#fffbe0" d="M9 102Q-3-92 19 102Z"/>'+
      '<path fill="var(--rec-pine)" d="M3 109H25L22 123H6Z"/></g>';
    // A rainy city through a window, with a mug and a small plant on the sill.
    if(n===21)return `
      ${repeat(14,i=>`<path fill="var(--rec-peak)" d="M${i*27-6} ${150+(i*53)%70}h24V260H${i*27-6}Z"/>`)}
      ${repeat(26,i=>`<rect fill="${i%3?'#ffe3a3':'#fff6d8'}" opacity="${.55+i%4*.1}" x="${(i*37)%352}" y="${168+(i*29)%80}" width="5" height="7" rx="1"/>`)}
      <path fill="var(--rec-pine)" opacity=".55" d="M0 232Q90 214 180 236T360 228V262H0Z"/>
      <g stroke="#dfe9ff" stroke-linecap="round" opacity=".38">
        ${repeat(18,i=>`<path stroke-width="${1+i%2}" d="M${22+i*16} ${30+(i*41)%120}l${-4-i%3} ${26+i%5*9}"/>`)}
      </g>
      ${repeat(16,i=>`<circle fill="#eef4ff" opacity=".5" cx="${30+(i*61)%290}" cy="${40+(i*47)%190}" r="${1.6+i%3*.9}"/>`)}
      <path fill="var(--rec-pine)" fill-rule="evenodd" d="M0 0H360V360H0ZM34 30H306Q322 30 322 46V252H34Z"/>
      <path fill="#2b3766" d="M26 252H330V274H26Z"/>
      <path fill="#fff1d6" d="M26 252H330V258H26Z"/>
      <path fill="#33417a" d="M0 300Q90 286 180 302T360 296V360H0Z"/>
      <path fill="none" stroke="var(--rec-haze)" stroke-width="5" opacity=".5" d="M0 318Q90 304 180 320T360 314M0 340Q90 326 180 342T360 336"/>
      <g transform="translate(222 212)">
        <path fill="#f2856d" d="M0 0H34V30Q34 40 24 40H10Q0 40 0 30Z"/>
        <path fill="none" stroke="#f2856d" stroke-width="5" d="M34 9Q46 10 45 20Q44 28 34 28"/>
        <path fill="none" stroke="#fff6e3" stroke-width="3" stroke-linecap="round" opacity=".8" d="M10-6Q4-16 11-24T9-40M23-8Q17-18 24-26"/>
      </g>
      <g transform="translate(70 250)">
        <path fill="#e0a671" d="M-14 0H14L10-20H-10Z"/>
        <path fill="#4fb59a" d="M0-20Q-24-34-12-52Q-2-38 0-20Q4-44 20-50Q22-30 0-20Z"/>
      </g>`;
    if(n===20)return `
      <path stroke="#fffce9" stroke-width="4" stroke-linecap="round" d="M10 68H45M165 103H226M268 82H319M282 92H350"/>
      <path fill="var(--rec-peak)" d="M0 162Q61 108 134 171Q164 137 215 170Q296 114 360 141V207H0Z"/>
      <path fill="var(--rec-pine)" d="M0 149Q81 141 139 198Q208 201 256 171T360 164V360H0Z"/>
      <path fill="#80ded1" d="M0 186H360V228H0Z"/>
      <path fill="#31afae" d="M0 209Q75 191 165 215T360 209V266H0Z"/>
      <path fill="#fff8da" d="M179 215L215 164V215ZM220 179L241 215H220ZM168 220H254L242 231H186Z"/>
      <path fill="#ffd09a" d="M211 199L188 215H211Z"/>
      <path stroke="#fffcec" stroke-width="4" stroke-linecap="round" d="M115 199H152M257 194H281M192 240H219M232 240H238M208 249H229"/>
      <path fill="#147d86" d="M0 243Q82 216 166 249T360 237V287Q287 337 182 287T0 310Z"/>
      <path fill="none" stroke="#90dfcb" stroke-width="5" d="M0 271Q76 242 161 275T360 270M0 326Q75 286 165 320T360 313"/>
      <g transform="translate(103 35) rotate(9)">
        <path stroke="#176575" stroke-width="4" d="M0-49V137"/>
        <path fill="#fdfcdc" d="M-48 76V51A48 48 0 0 1 48 51V76Z"/>
        <path fill="#4fc3b8" d="M-42 72V51A42 42 0 0 1 42 51V72Z"/>
        <path stroke="#fffde1" stroke-linecap="round" stroke-width="7" d="M-29 44Q-24 27-12 24" fill="none"/>
        <path fill="#ffcb82" d="M14 28L18 41 30 45 18 49 14 62 10 49-2 45 10 41Z"/>
        <ellipse fill="#fbffeb" cy="74" rx="48" ry="12"/>
        <ellipse fill="#146579" cy="74" rx="40" ry="7"/>
        <circle cy="82" r="10" fill="var(--rec-sun)"/>
        <path fill="#f78857" d="M-12 114H13Q18 148-6 192L-28 188Q-9 153-12 114Z"/>
        <circle fill="#fff1c4" cy="133" r="5"/>
      </g>`;
    if(n===19)return `
      <g fill="#bcf9ff">
        ${repeat(17,i=>`<circle cx="${22+(i*67+i*i*43)%153}" cy="${23+(i*43+i*i*3)%89}" r="${.8+i%3*.57}"/>`)}
        <path d="M72 55l2 8 8 2-8 2-2 8-2-8-8-2 8-2zM173 26l2 6 6 2-6 2-2 6-2-6-6-2 6-2z"/>
      </g>
      <path fill="var(--rec-peak)" d="M0 177L65 145 114 167 176 154 211 173 279 127 326 150 360 144V360H0Z"/>
      <path fill="#243365" d="M0 172Q112 152 217 201T360 175V360H0Z"/>
      <g transform="translate(78 81)">
        <path fill="#b5c8ea" d="M6 74V49A46 46 0 0 1 98 49V74Z"/>
        <path fill="#49618b" d="M6 49A46 46 0 0 1 52 3Q27 10 27 51H6Z"/>
        <path fill="#26315f" d="M61 4Q82 7 90 27L74 31Q69 14 57 11Z"/>
        <g transform="translate(76 19) rotate(-14)">
          <path fill="#162451" d="M-8-6H36V6H-8Z"/>
          <path fill="#90ffe5" d="M30-9H37V9H30Z"/>
        </g>
        <path fill="#ddd9ff" d="M6 51H98V96H6Z"/>
        <path fill="#49618b" d="M6 51H34V96H6Z"/>
        <path stroke="#162451" stroke-width="6" d="M0 51H104"/>
        <path stroke="#ffbf6c" stroke-width="10" stroke-dasharray="8 6" d="M41 67H92"/>
      </g>
      <path fill="var(--rec-pine)" d="M0 202Q107 135 217 184T360 196V360H0Z"/>
      <path fill="#4c6890" d="M158 164Q247 185 177 208T232 246L193 258Q104 228 165 205T155 164"/>
      <path fill="#23576c" d="M0 238Q139 284 360 194V360H0Z"/>
      <path fill="#102143" d="M0 259Q186 292 360 240V360H0Z"/>
      ${repeat(8,i=>`<path fill="#142249" transform="translate(${i<3?12+24*i:242+(i-3)*24} ${i<3?123+18*i:148+(7-i)*13})" d="M0 0L-14 42H-8L-24 89H24L8 42H14Z"/>`)}
      ${repeat(23,i=>`<g transform="translate(${23+i*14} ${263+i*21%55+17*Math.sin(i*.81)})">
        <circle fill="#7effc6" r="${6+i%6}" opacity=".18"/>
        <circle fill="${i%2?'#95ffd5':'#fff9a6'}" r="${1.5+i%3}"/>
      </g>`)}`;
    if(n===18)return `
      <path fill="none" stroke="var(--rec-pine)" stroke-width="4" stroke-linecap="round"
        d="M45 59q11-3 18 6q4-13 16-17M90 36q7-3 14 4q3-9 11-10M163 69q8-4 16 3q5-11 14-9"/>
      <path fill="var(--rec-peak)" d="M0 152H360V360H0Z"/>
      <path fill="#ffefae" d="M202 155h81l-47 4zm27 8h42l-67 4zm-13 12h47l-19 4z"/>
      <g transform="rotate(-8 132 190)">
        <path fill="var(--rec-pine)" d="M126 72h4v128h-4zM54 182l159 5-28 26H78Z"/>
        <path fill="#ff6e50" d="M122 79Q80 120 66 176h56Z"/>
        <path fill="#fff9db" d="M135 95v81h64ZM122 117v19l-43 9 9-16Z"/>
      </g>
      <path fill="#fffceb" d="M0 198q46-30 101-6t127 0q60-30 132-1V360H0Z"/>
      <path fill="#249fa9" d="M0 208q46-30 101-6t127 0q60-30 132-1V360H0Z"/>
      <path fill="var(--rec-peak)" d="M0 230q48-22 133 12t227-54v172H0Z"/>
      <path fill="#fffceb" d="M0 231Q41 181 98 224Q199 316 360 204V360H0Z"/>
      <path fill="var(--rec-pine)" d="M0 247Q41 197 98 236Q195 324 360 216V360H0Z"/>
      <path fill="#217e8c" d="M0 271Q32 225 102 275T360 249V360H0Z"/>
      <path fill="#ffdb9d" d="M0 348Q121 301 187 314T360 283V360H0Z"/>
      <path fill="#fffdec" d="M0 344Q121 297 187 310T360 279v12Q242 339 177 324T0 359Z"/>
      ${repeat(9,i=>`<circle fill="#fffdec" cx="${22+i*11}" cy="${213-8*Math.sin(i*11)-24*Math.sin(.39*i)}" r="${2+i%4}"/>`)}`;
    if(n>=16)return morning();
    return [coast,coast,bloom,orbit,city,orbit,bloom,bloom,coast,city,bloom,orbit,city,coast][n]?.();
  }
  function sleeve(n){
    const id='recordInk'+(++serial);
    return `<svg viewBox="0 0 360 360" class="rec-sleeve">
      <defs>
        <linearGradient id="${id}" x2="0" y2="1">
          <stop stop-color="var(--rec-sky)"/><stop offset=".61" stop-color="var(--rec-haze)"/>
        </linearGradient>
        <clipPath id="${id}Cut"><path d="M10 10H342V114L306 148V210L342 244V350H10Z"/></clipPath>
      </defs>
      <path fill="#fffbed" d="M5 0H349V119L313 153V205L349 239V360H5Q0 360 0 355V5Q0 0 5 0"/>
      <g clip-path="url(#${id}Cut)">
        <path fill="url(#${id})" d="M0 0H360V360H0Z"/>
        <circle fill="var(--rec-sun)" cx="244" cy="89" r="46"/>
        <g fill="none" stroke="var(--rec-sun)" opacity=".56">
          <circle cx="244" cy="89" r="51"/><circle cx="244" cy="89" r="58"/>
        </g>
        ${landscape(n) || `<path fill="#fff9e8" d="M-8 73H157Q157 65 130 65Q124 50 103 56Q87 22 52 49Q16 44 17 66Z
          M218 131H366V101Q338 99 324 115Q307 106 297 122Q240 122 218 131"/>
        <path d="M52 83h43M106 83h28M192 138h74" stroke="#fff9e8" stroke-width="3" stroke-linecap="round"/>
        <path d="M-5 193L64 156 98 166 151 121 193 121 230 158 265 162 317 133 364 155V236H0Z" fill="var(--rec-peak)" opacity=".5"/>
        <path fill="var(--rec-peak)" d="M-4 218Q91 179 145 101H178Q234 174 356 217V249H0Z"/>
        <path fill="#263d67" opacity=".31" d="M156 101H178Q234 174 356 217L198 206 176 153 165 146Z"/>
        <path fill="#fffcee" d="M101 153Q127 128 145 101H178Q194 124 227 152L193 135 200 151 176 134 174 157 158 135 132 164 138 139Z"/>
        <path fill="var(--rec-pine)" d="M0 177Q47 169 112 208T241 203L309 174H360V296H0Z"/>
        <path fill="#93d9b2" d="M0 239Q85 180 185 228T360 201V360H0Z"/>
        <path fill="#55b5b0" d="M117 236Q290 246 179 291T305 359H36Q67 317 156 286T117 236"/>
        <path fill="#fffeea" opacity=".7" d="M155 254h79l-51 4zm-26 43h67l-22 4zm-35 12h48l-18 4z"/>
        <g transform="rotate(-6 166 252)">
          <path fill="#27455c" fill-rule="evenodd" d="M0 241H360V360H0Z
            ${repeat(5,i=>'M'+(i*74+3)+' 360v-75a30 30 0 0 1 60 0v75Z')}"/>
          <path d="M0 243h360" stroke="#ffbf73" stroke-width="4"/>
          ${repeat(3,i=>`<g transform="translate(${21+i*91} 208)">
            <rect width="89" height="32" rx="7" fill="#fffcee"/>
            <path d="M0 23h89" stroke="#ed5545" stroke-width="9"/>
            <path d="M6 11h77" stroke="#364e68" stroke-width="11" stroke-dasharray="11 3"/>
            <path d="M7 11h72" stroke="var(--rec-sun)" stroke-width="6" stroke-dasharray="7 7"/>
          </g>`)}
        </g>
        <path fill="var(--rec-pine)" d="M0 285Q64 276 161 335Q277 333 356 255V360H0Z"/>
        ${repeat(9,i=>`<path fill="var(--rec-pine)" transform="translate(${i<4?i*24:225+(i-4)*26} ${i<4?214+i*22:260-(i-4)*15})" d="M0 0L-15 37H-9L-25 74H25L10 37H15Z"/>`)}
        ${repeat(22,i=>`<circle fill="${i%2?'var(--rec-sun)':'#fffaf0'}" cx="${20+i*15}" cy="${325+17*Math.sin(i*.58)+i%3*4}" r="${2+i%3}"/>`)}
        `}
        <path fill="white" opacity=".13" d="M0 0H148L0 329Z"/>
      </g>
      <path d="M5 1V359" stroke="#c8baa3" stroke-width="2" opacity=".75"/>
    </svg>`;
  }
  window.paintRecord=(host,info)=>{
    let frame=host.querySelector('.rec-frame');
    if(!frame){
      frame=document.createElement('div');
      frame.className='rec-frame';
      frame.setAttribute('aria-hidden','true');
      frame.innerHTML='<div class="rec-disc"><div class="rec-label"><img alt="" src="brand.webp"></div></div>';
      host.replaceChildren(frame);
    }
    frame.dataset.playing=String(!!info.playing);
    applyInk(frame,info);
  };
  window.paintSleeve=(host,info)=>{
    const label=host.querySelector('i:empty');
    if(label)label.innerHTML='<img alt="" src="brand.webp">';
    applyInk(host,info);
  };
  function applyInk(frame,info){
    const found=names.indexOf(info.track);
    const n=found<0?Math.abs(Math.trunc(info.index)||0)%palettes.length:found;
    if(frame.dataset.ink===String(n))return;
    frame.dataset.ink=String(n);
    frame.querySelector('.rec-sleeve')?.remove();
    frame.insertAdjacentHTML('beforeend',sleeve(n));
    ['sky','haze','peak','pine','sun'].forEach((key,i)=>frame.style.setProperty('--rec-'+key,palettes[n][i]));
  };
})();

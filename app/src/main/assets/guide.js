// Cartigan control map. Coordinates follow the launch illustration in motion.js.
(() => {
  'use strict';
  let instance = 0;
  function illustration(){
    const id='thorHelp'+(++instance), metal='url(#'+id+'Metal)';
    const holder=document.createElement('div');
    holder.className='guide-map';
    const stick=(x,y)=>`<g transform="translate(${x} ${y})">
      <circle r="20" fill="#03040c" stroke="var(--accent)" stroke-width="2"/>
      <circle r="16.7" fill="${metal}"/><circle r="13.5" fill="#1d1f2c" stroke="#595e71"/>
      <path d="M-9 -5Q0 -16 9 -5" fill="none" stroke="#83899f" opacity=".56"/>
    </g>`;
    const face=['X','A','B','Y'].map((key,i)=>
      `<g transform="translate(${118+[0,17,0,-17][i]} ${119+[-17,0,17,0][i]})">
        <circle r="10.7" fill="#0b0d18" stroke="#656b82"/>
        <circle r="9" fill="${metal}"/><text y="4.3" font-size="12" fill="${['#99ccff','#ff968f','#ffe384','#95f5bb'][i]}">${key}</text>
      </g>`).join('');
    const leads=[
      [-136,89,-151,56,-195,'Select','Search'], [136,89,151,56,195,'Start','Settings'],
      [-139,118,-167,115,-200,'L3','Apps'], [144,119,168,115,200,'A / B','Open / Back'],
      [-128,167,-167,172,-200,'D-pad','Move'],[132,171,167,172,200,'R3','Layout']
    ].map(([x,y,bend,ty,tx,key,label])=>`
      <path d="M${x} ${y}H${bend}V${ty}H${tx}" stroke="var(--accent)" opacity=".84" fill="none" stroke-width="1.8" stroke-linejoin="round"/>
      <circle cx="${x}" cy="${y}" r="2.6" fill="var(--accent)"/>
      <text x="${tx}" y="${ty-7}" font-size="15">${key}</text>
      <text x="${tx}" y="${ty+17}" font-size="14" font-weight="500">${label}</text>`).join('');
    holder.innerHTML=`<svg xmlns="http://www.w3.org/2000/svg" role="img" aria-label="AYN Thor controls. D-pad or stick moves, L3 opens apps, R3 changes layout, A opens, B returns, X pins or favorites, Y edits or shows details. Select searches, Start opens settings. L and R page, triggers change folders inside a library." viewBox="-248 0 496 264" width="100%" height="100%" text-anchor="middle" font-weight="700" fill="currentColor">
      <defs>
        <linearGradient id="${id}Metal" x2="0" y2="1">
          <stop stop-color="#61667b"/><stop offset=".49" stop-color="#323647"/><stop offset="1" stop-color="#10131f"/>
        </linearGradient>
        <linearGradient id="${id}Screen" x2=".8" y2="1">
          <stop stop-color="#272765"/><stop offset="1" stop-color="#070f28"/>
        </linearGradient>
      </defs>
      <g font-size="15">
        <text x="-88" y="19">L / R · Pages</text><text x="84" y="19">L2 / R2 · Folders</text>
      </g>
      <path d="M-115 27V40M115 27V40" fill="none" stroke="var(--accent)" stroke-width="2"/>
      <g fill="${metal}" stroke="#080c16">
        <rect x="-139" y="39" width="48" height="38" rx="10"/>
        <rect x="91" y="39" width="48" height="38" rx="10"/>
      </g>
      <rect x="-87" y="35" width="174" height="42" rx="8" fill="#121526" stroke="#474e6b" stroke-width="2"/>
      <rect x="-81" y="40" width="162" height="26" rx="4" fill="url(#${id}Screen)"/>
      <text y="58" fill="#f7faff" font-size="13" letter-spacing="3.4">CARTIGAN</text>
      <rect x="-157" y="75" width="314" height="149" rx="19" fill="${metal}" stroke="#11131a" stroke-width="3"/>
      <rect x="-155" y="73" width="310" height="144" rx="18" fill="#20222a" stroke="#424754"/>
      <rect x="-142" y="69" width="284" height="10" fill="${metal}" rx="4"/>
      <path d="M-130 71H-94M94 71H130" stroke="#858896" stroke-width="2" stroke-linecap="round"/>
      <rect x="-72" y="81" width="144" height="130" rx="6" fill="#05060a"/>
      <rect x="-68" y="85" width="136" height="122" rx="3" fill="url(#${id}Screen)"/>
      <g fill="white" font-size="14">
        <text y="106" font-size="11.5" letter-spacing="1.5" fill="#b5cafa">FOLDERS</text>
        <text y="127">X Pin · Y Edit</text>
        <path d="M-51 143H51" stroke="#7b8baf" opacity=".55"/>
        <text y="163" font-size="11.5" letter-spacing="1.5" fill="#b5cafa">GAMES</text>
        <text y="185">X Fav · Y Details</text>
      </g>
      ${[-1,1].map(s=>`<g fill="#060912">
        ${Array.from({length:6},(_,i)=>`<circle cx="${s*(89+i*4.6)}" cy="199" r="1.45"/>`).join('')}
        <rect x="${s*136-8}" y="86" width="16" height="6" rx="3"/>
        <circle cx="${s*136}" cy="199" r="7"/>
      </g>`).join('')}
      <path d="M-140 199l4 -4 4 4v4h-8zM139 196l-4 3 4 3" fill="none" stroke="#ccc"/>
      ${stick(-122,118)}${stick(112,171)}
      <path d="M-115 148h12v13h13v12h-13v13h-12v-13h-13v-12h13Z" fill="${metal}" stroke="#07090c" stroke-width="2"/>
      ${face}${leads}
      <g font-size="14" font-weight="500"><text y="250">Move either stick to browse. Press it for L3 or R3.</text></g>
    </svg>`;
    return holder;
  }

  const topics=[
    ['Getting around',['D-pad / stick','Move the selection'],['A  /  B','Open or go back'],['Start / Select','Settings or search']],
    ['Folders & games',['X','Pin folder or favorite game'],['Y','Edit folder or see details'],['L2  /  R2','Change folders in a library']],
    ['Browsing',['L  /  R','Turn pages'],['L3  /  R3','Apps or layout'],['Touch','Lift a folder. Pull its tab down to close.']],
    ['Home shortcuts',['Up','From the first row on paired screens'],['Left  /  Right','Choose a shortcut'],['A  /  B','Open or return to folders']],
    ['Settings',['Left  /  Right','Switch categories'],['Y','Find a setting'],['X','Open the console hub']],
    ['Keyboard navigation',['Arrows','Move the selection'],['Enter  /  Esc','Open or go back'],['Q  /  E','Turn pages']],
    ['Keyboard shortcuts',['S or /','Settings or search'],['H  /  M','Hub or top controls'],['V  /  W','Change view or swap screens']]
  ];

  function show(menu,back){
    // Keep the focus targets in place while paging. Even on a short lower
    // screen, no controller input needs to scroll past the illustration.
    const page=menu('Controls',[
      ['Prev',()=>turn(-1),'L'],['Next',()=>turn(1),'R']
    ],back,1);
    page.classList.add('control-guide');
    const count=document.createElement('output');
    const body=document.createElement('div');
    body.className='guide-body';
    body.setAttribute('aria-live','polite');
    const map=illustration();
    const length=topics.length+1;
    let index=0;
    function turn(by){
      index=(index+by+length)%length;
      count.textContent=(index+1)+' / '+length;
      if(!index)return body.replaceChildren(map);
      const [title,...bindings]=topics[index-1];
      const heading=document.createElement('strong');
      heading.textContent=title;
      body.replaceChildren(heading);
      for(const [shortcut,description] of bindings){
        const row=document.createElement('div');
        const key=document.createElement('kbd');
        key.textContent=shortcut;
        row.append(key,description);
        body.append(row);
      }
    }
    page.querySelector('h2').after(count,body);
    turn(0);
    page.pad=key=>{
      if(!['l','r','left','right'].includes(key))return false;
      Sound.play('page');
      turn(key==='l'||key==='left'?-1:1);
      return true;
    };
  }
  window.Guide=Object.freeze({show});
})();

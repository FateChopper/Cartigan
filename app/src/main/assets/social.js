// Player cards are local snapshots. Only a nickname and six appearance choices travel.
window.Social=(()=>{
  'use strict';
  const fields={
    Backdrop:['Lagoon','Berry','Apricot','Grape','Mint','Midnight'],
    Complexion:['Honey','Peach','Amber','Chestnut','Cocoa','Rose'],
    Hair:['Waves','Fringe','Curls','Crop','Buns','Shaved'],
    Color:['Ink','Hazelnut','Silver','Ocean','Cherry','Sun'],
    Expression:['Smile','Wink','Joy','Dreamy'],
    Accessory:['Headset','Glasses','Star','Blush','None']
  };
  const choices=Object.values(fields);
  const nickname=s=>Array.from(typeof s==='string'?s.normalize().replace(/[\u0000-\u001f\u007f-\u009f\u200e\u200f\u202a-\u202e\u2066-\u2069]/g,'').trim():'').slice(0,18).join('');
  function normalize(a){
    return {name:nickname(a?.name)||'Player',style:choices.map((set,i)=>{
      const n=a?.style?.[i];
      return Number.isInteger(n)&&n>=0&&n<set.length?n:0;
    })};
  }
  const encode=a=>'TB1-'+a.style.join('')+'-'+a.name;
  function decode(text){
    const m=typeof text==='string'&&text.trim().match(/^tb1-([0-5]{4}[0-3][0-4])-(.{1,36})$/iu);
    if(!m||!nickname(m[2]))return null;
    return normalize({name:m[2],style:Array.from(m[1],Number)});
  }
  const count=n=>Number.isSafeInteger(n)&&n>0?n:0;
  function format(seconds){
    const n=count(Math.floor(seconds)),h=Math.floor(n/3600),m=Math.floor(n/60)%60;
    return h?h+'h '+m+'m':m?m+'m '+n%60+'s':n+'s';
  }

  // SVG markup uses only predefined paths and validated palette indices.
  function portrait([bg,skin,hair,dye,mood,extra]){
    const color=['#05accc','#ed5e93','#ff9946','#805bea','#09b996','#394a89'][bg];
    const face=['#f6ba85','#ffd8ba','#cc8856','#9f5f43','#704034','#f7c5be'][skin];
    const ink=['#28203c','#75402d','#dce6ef','#144c85','#c53756','#fed064'][dye];
    const bangs=[
      'M24 56Q12 22 43 19Q54 7 76 18L87 14Q88 27 92 30Q105 38 96 61L84 49Q77 42 77 34Q64 55 37 53L43 45Z',
      'M23 60Q14 17 60 14Q101 14 97 60L87 51L85 42L82 50H57L54 41L52 50H35Z',
      'M22 56Q6 43 22 35Q14 17 38 21Q42 4 60 16Q74 3 83 20Q102 16 99 34Q113 46 96 56Q86 57 81 46Q72 53 60 44Q49 54 41 46Q35 58 22 56Z',
      'M23 58Q18 17 60 15Q101 16 97 58L89 49L82 36Q60 44 37 36L30 50Z',
      'M22 62Q16 17 60 13Q104 17 98 62Q70 52 60 33Q47 54 22 62Z',''
    ];
    const eyes=['M45 63v5M75 63v5','M45 63v5M71 66l7-3','M40 66q5-8 10 0M70 66q5-8 10 0','M40 65q5 6 10 0M70 65q5 6 10 0'];
    return `<svg viewBox="0 0 120 120" aria-hidden="true">
      <rect width="120" height="120" rx="34" fill="${color}"/>
      <path fill="#fff" opacity=".2" d="M0 0h120v22L0 83Z"/>
      <path fill="#fff" d="M13 14l2 6 6 2-6 2-2 6-2-6-6-2 6-2ZM105 69l2 5 5 2-5 2-2 5-2-5-5-2 5-2Z"/>
      <path fill="#182949" d="M22 120q7-28 38-28t38 28"/>
      <path fill="#fff" d="M43 98q17-9 34 0l-17 17Z"/>
      ${hair===4?`<g fill="${ink}"><circle cx="31" cy="25" r="16"/><circle cx="89" cy="25" r="16"/></g>`:''}
      <g fill="${face}"><circle cx="25" cy="67" r="10"/><circle cx="95" cy="67" r="10"/>
      <rect x="24" y="19" width="72" height="79" rx="35"/></g>
      <path fill="${ink}" d="${bangs[hair]}"/>
      <g stroke="#231931" fill="none" stroke-linecap="round">
      <path d="${eyes[mood]}" stroke-width="5"/>
      <path d="${mood===2?'M52 79q8 14 16 0Z':'M54 80q6 6 12 0'}" stroke-width="3"/>
      </g>
      ${[
        '<path d="M17 62Q17 14 60 14T103 62" fill="none" stroke="#f1ffff" stroke-width="6"/><g fill="#faffff" stroke="#213054" stroke-width="3"><rect x="11" y="52" width="16" height="29" rx="8"/><rect x="93" y="52" width="16" height="29" rx="8"/></g>',
        '<g stroke="#20263a" stroke-width="3" fill="none"><circle cx="44" cy="65" r="12"/><circle cx="76" cy="65" r="12"/><path d="M56 65h8"/></g>',
        '<path fill="#ffe75b" stroke="#fff" stroke-width="2" d="M87 27l4 8 9 1-7 7 2 9-8-5-8 5 2-9-7-7 9-1Z"/>',
        '<path stroke="#ff657a" stroke-width="6" stroke-linecap="round" d="M34 76h8M78 76h8"/>',''
      ][extra]}
    </svg>`;
  }

  const symbols={
    Favorites:['#ce7c06','M12 2l3.1 6.5 7.1 1-5.1 5 .9 7L12 18l-6.4 3.5 1.2-7-5-5 7-1Z'],
    'Play history':['#2976db','M3 10a9 9 0 1 1 1.5 7M3 4v6h6m3-3v6l4 2'],
    'Edit avatar':['#8c58cd','M5 21H2l.5-4L16 3.5q2-2 4 0t0 4ZM14 6l4 4M10 21h11'],
    Friends:['#db526f','M13 8a4 4 0 1 1-8 0 4 4 0 1 1 8 0ZM2 20v-1a7 5 0 1 1 14 0v1m0-16a4 4 0 0 1 0 8m2 2q4 1 4 6'],
    'Share my card':['#078c79','M5 9H3v12h18V9h-2M12 15V2m-5 5 5-5 5 5'],
    Back:['#507883','M10 4l-7 7 7 7M4 11h10q7 0 7 8']
  };
  function element(tag,cls,text){
    const el=document.createElement(tag);el.className=cls;
    if(text!==undefined)el.textContent=text;
    return el;
  }
  // Bind to the current dialog only. Closing it releases every profile reference.
  function navigate(key,focus,highlight){
    const page=document.getElementById('sheet').children[0];
    if(!page?.playerNav)return false;
    return page.playerNav(key,focus,highlight);
  }
  function open({p,menu,field,save,close,say,roms,apps,send,play}){
    const self=normalize(p.avatar);
    const friends=[...new Set(p.friends.map(decode).filter(Boolean).map(encode))];
    const games=new Map([...roms,...apps].map(t=>[t.id,t]));
    const log=[...new Set([...Object.keys(p.plays),...Object.keys(p.playtime)])]
      .map(id=>({game:games.get(id),plays:count(p.plays[id]),time:count(p.playtime[id])}))
      .filter(x=>x.plays||x.time).sort((a,b)=>b.time-a.time||b.plays-a.plays);
    const stars=p.favorites.map(id=>games.get(id)).filter(Boolean)
      .map(game=>({game,plays:count(p.plays[game.id]),time:count(p.playtime[game.id])}));
    const total=log.reduce((sum,x)=>sum+x.time,0);
    const tick=()=>Sound.play('stamp');
    function card(a=self,caption='',kind='list'){
      const section=document.getElementById('sheet').children[0];
      section.classList.add('player-sheet');section.dataset.page=kind;
      const buttons=Array.from(section.children).filter(n=>n.tagName==='BUTTON');
      const pass=element('aside','player-pass');
      const label=element('div','player-ribbon',a===self?'Player passport':'Friend passport');
      const head=element('div','player-face');
      head.innerHTML=portrait(a.style);
      const name=element('b','player-name',a.name);
      pass.append(label,head,name);
      if(caption)pass.append(element('small','player-caption',caption));
      else{
        const stats=element('div','player-stats');
        for(const [value,title] of [[log.length,'Played'],[format(total),'Play time']]){
          const stat=element('div','');stat.append(element('b','',String(value)),element('small','',title));stats.append(stat);
        }
        pass.append(stats);
      }
      section.append(pass);
      section.style.setProperty('--pass-rows',String(section.children.length-1));
      if(kind==='home'){
        for(const b of buttons){
          const key=b.children[0].textContent;
          const [color,path]=symbols[key];
          const icon=element('i','player-symbol');
          icon.style.setProperty('--dye',color);
          icon.innerHTML='<svg viewBox="0 0 24 24" aria-hidden="true"><path d="'+path+'"/></svg>';
          b.append(icon);
        }
        section.playerNav=(key,i,highlight)=>{
          if(!['left','right','up','down'].includes(key))return false;
          const next=key==='left'||key==='right'?i^1:(i+(key==='up'?4:2))%6;
          Sound.play('move');highlight(next);return true;
        };
      }
      section.scrollTop=0;
      buttons.find(b=>b.classList.contains?.('current'))?.scrollIntoView({block:'nearest'});
      return {section,buttons,head};
    }
    function home(i=0){
      menu('Player lounge',[
        ['Favorites',()=>shelf(true),String(stars.length)],
        ['Play history',()=>shelf(false),String(log.length)],
        ['Edit avatar',()=>edit()],
        ['Friends',()=>circle(),String(friends.length)],
        ['Share my card',share]
      ],close,i);
      card(self,'','home');
    }
    function edit(i=0,original=normalize(self)){
      function set(n){p.avatar=normalize(self);save();tick();edit(n,original);}
      function change(k,step){
        const size=choices[k].length;
        self.style[k]=(self.style[k]+size+step)%size;set(k+1);
      }
      menu('Avatar studio',[
        ['Nickname',()=>field('Nickname',self.name,v=>{self.name=nickname(v)||'Player';set(0);},()=>edit(0,original),'Use a nickname, up to 18 characters.'),self.name],
        ...Object.keys(fields).map((key,k)=>[key,()=>change(k,1),choices[k][self.style[k]]]),
        ['Surprise me',n=>{self.style=choices.map(v=>Math.floor(Math.random()*v.length));set(n);}],
        ['Restore original',n=>{Object.assign(self,normalize(original));set(n);}]
      ],()=>home(2),i);
      const {section,buttons}=card(self,'Use ← → to change styles. Changes save automatically.','edit');
      section.playerNav=(key,n)=>{
        if(n<1||n>6||(key!=='left'&&key!=='right'))return false;
        change(n-1,key==='left'?-1:1);return true;
      };
      choices.forEach((set,k)=>{
        const hint=buttons[k+1].children[1];
        const dots=element('i','player-samples');
        const palette=[['#05accc','#ed5e93','#ff9946','#805bea','#09b996','#394a89'],['#f6ba85','#ffd8ba','#cc8856','#9f5f43','#704034','#f7c5be'],null,['#28203c','#75402d','#dce6ef','#144c85','#c53756','#fed064']][k];
        set.forEach((s,n)=>{
          const dot=element('i',n===self.style[k]?'chosen':'');
          if(palette)dot.style.background=palette[n];
          dots.append(dot);
        });
        hint.prepend(dots);
      });
    }
    function art(button,game){
      const image=element('img','player-art');
      image.alt='';
      const src=game?.art;
      if(typeof src==='string'&&/^(?:blob:|data:image\/|https:\/\/appassets\.androidplatform\.net\/cover\/)/.test(src)){
        image.onerror=()=>image.remove();image.src=src;button.append(image);
      }
    }
    function shelf(favorite,page=0,focus=0){
      const titles=favorite?stars:log, entries=titles.slice(page*8,page*8+8);
      const rows=entries.map(({game,plays,time},i)=>[
        game?.title||'Unavailable title',()=>{
          const back=()=>shelf(favorite,page,i);
          const actions=game&&play?[['Play',()=>play(game),game.system]]:[];
          menu(game?.title||'Unavailable title',actions,back,0,
            plays+' '+(plays===1?'launch':'launches')+' · '+format(time)+' estimated');
          const view=card();
          if(actions.length)art(view.buttons[0],game);
        },favorite?game.system:format(time)
      ]);
      if(page)rows.push(['Previous page',()=>shelf(favorite,page-1)]);
      if((page+1)*8<titles.length)rows.push(['Next page',()=>shelf(favorite,page+1)]);
      const message=favorite?'Press X on a game in your library to add a favorite.':'Launch a game from Cartigan to start tracking.';
      menu(favorite?'Favorites':'Play history',rows,()=>home(favorite?0:1),focus,
        !entries.length?message:favorite?'':format(total)+' estimated · Most played first');
      const {buttons}=card();
      entries.forEach(({game},i)=>art(buttons[i],game));
      Sound.play('journal');
    }
    function share(){
      const code=encode(self);
      menu('My player card',[['Share code',()=>send('share',{value:code})]],()=>home(4),0,
        'Only your nickname and avatar are included.');
      const {section}=card();
      const node=element('code','player-code',code);
      section.querySelector('p').append(node);
    }
    function circle(i=0){
      menu('Friends',[
        ['Add a friend',()=>field('Friend code','',v=>{
          const a=decode(v);
          if(!a)return say('Check the code. It should start with TB1-');
          const code=encode(a);
          if(friends.includes(code))return say('This card is already saved');
          friends.unshift(code);p.friends=friends;save();tick();circle(1);
        },()=>circle(),'Enter a code from another player.')],
        ...friends.map((code,i)=>{
          const a=decode(code);
          return [a.name,()=>menuFriend(a,i),'View card'];
        })
      ],()=>home(3),i,'Cards stay on this device or your selected profile storage.');
      const {buttons}=card();
      friends.forEach((code,i)=>{
        const face=element('i','player-mini');
        face.innerHTML=portrait(decode(code).style);buttons[i+1].append(face);
      });
    }
    function menuFriend(a,i){
      menu('Friend card',[['Remove card',()=>{
        menu('Remove this card?',[
          ['Remove',()=>{friends.splice(i,1);p.friends=friends;save();circle();}]
        ],()=>menuFriend(a,i),1);
        card(a,'Saved locally');
      }]],()=>circle(i+1));
      card(a,'Saved locally');
    }
    home();
  }
  // The companion display receives appearance indices only. Recheck every
  // value before drawing, even if the main display already normalized it.
  function style(values){
    const input=Array.isArray(values)?values:[];
    return choices.map((set,i)=>{
      const n=input[i];
      return Number.isInteger(n)&&n>=0&&n<set.length?n:0;
    });
  }
  function localPortrait(values){
    const image=document.createElement('img');
    image.alt='';
    image.draggable=false;
    image.src='data:image/svg+xml;charset=utf-8,'+encodeURIComponent(
      portrait(style(values)).replace('<svg ','<svg xmlns="http://www.w3.org/2000/svg" ')
    );
    return image;
  }
  return {open,format,navigate,style,portrait:localPortrait};
})();

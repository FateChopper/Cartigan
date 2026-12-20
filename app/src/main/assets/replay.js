// The active Quick host owns this page. Never move or duplicate its WebView.
window.QuickPlay = (actions, state = {group:0, query:''}) => {
  const {menu, highlight, games, profile, active, back, play, field} = actions;
  const page = menu('Recent games', [
    ['Previous', () => move(-1)],
    ['Launch', confirm],
    ['Next', () => move(1)]
  ], back, 1);
  page.classList.add('cq', 'qp');
  const [prev, start, next, exit] = page.querySelectorAll('button');
  const heading = page.querySelector('h2');
  heading.textContent = 'Saved games';
  const position = document.createElement('small');
  const art = document.createElement('div');
  const caption = document.createElement('strong');
  const platform = document.createElement('span');
  const footer = document.createElement('div');
  art.className = 'qp-art';
  caption.setAttribute('aria-live', 'polite');
  heading.append(position);
  start.replaceChildren(art, caption, platform);
  footer.className = 'qp-foot';
  footer.append('A   Launch',exit);
  page.append(footer);
  prev.setAttribute('aria-label','Previous game');
  next.setAttribute('aria-label','Next game');
  prev.textContent = '‹';
  next.textContent = '›';
  let titles = [], index = 0;

  const shelves = [['recent','Recent'],['favorites','Favorites'],['pins','Pinned'],['later','Play later']];
  const tabs = document.createElement('div');
  tabs.className = 'qp-tabs';
  tabs.setAttribute('role','group');
  tabs.setAttribute('aria-label','Saved games');
  const keys = shelves.map(([,label],i) => {
    const b = document.createElement('button');
    b.textContent = label;
    b.onclick = () => selectTab(i);
    tabs.append(b);
    return b;
  });
  const find = document.createElement('button');
  find.className = 'qp-find';
  find.textContent = state.query ? '× '+state.query : 'Search';
  find.title = state.query ? 'Clear search' : 'Select · Search saved games';
  find.setAttribute('aria-label',find.title);
  find.onclick = search;
  tabs.append(find);
  heading.after(tabs);
  markTab();

  function markTab() {
    keys.forEach((b,i)=>b.setAttribute('aria-pressed',String(state.group===i)));
  }
  function selectTab(group) {
    if (active()!==page) return;
    Sound.play('bank');
    state.group = (group+shelves.length)%shelves.length;
    markTab();
    page.libraryChanged();
  }
  function search() {
    if (active()!==page) return;
    let keyboard;
    const show = query => {
      if (keyboard && !keyboard.isConnected) return;
      QuickPlay(actions,{group:state.group,query});
    };
    if (state.query) return show('');
    field('Search saved games','',value=>show(value.trim()),()=>show(''),'Match a title or system. Use L / R to change tabs.');
    keyboard = document.querySelector('#sheet .tk-board');
    keyboard.classList.add('cq-keys');
  }

  function refresh() {
    const selected = titles[index]?.id;
    const ids = profile()[shelves[state.group][0]];
    const wanted = new Set(ids);
    const available = new Map();
    for (const game of games()) {
      if (wanted.has(game.id)) available.set(game.id, game);
    }
    const terms = state.query.toLocaleLowerCase().split(/\s+/).filter(Boolean);
    titles = ids.map(id=>available.get(id)).filter(game=>{
      if (!game) return false;
      const key = (game.title+' '+game.system).toLocaleLowerCase();
      return terms.every(term=>key.includes(term));
    });
    index = Math.max(0, titles.findIndex(t=>t.id===selected));
    draw();
  }

  function draw() {
    const game = titles[index];
    prev.disabled = next.disabled = titles.length < 2;
    start.disabled = !game;
    position.textContent = game ? (index+1)+' / '+titles.length : '';
    caption.textContent = game?.title || (state.query ? 'No matches' : 'No saved games');
    platform.textContent = game?.system || (state.query ? 'Clear search or change tabs' : 'Try another tab');
    start.setAttribute('aria-label',game ? 'Launch '+game.title : 'No recent games');
    art.textContent = game?.title.slice(0,2) || '–';
    if (game?.art && /^(blob:|data:image\/|https:\/\/appassets\.androidplatform\.net\/cover\/)/i.test(game.art)) {
      const image = new Image();
      image.alt = '';
      image.onerror = () => image.remove();
      image.src = game.art;
      art.append(image);
    }
  }

  function move(step) {
    if (active()!==page || titles.length<2) return;
    index = (index+step+titles.length)%titles.length;
    draw();
    highlight(1);
  }

  function confirm() {
    if (active()!==page) return;
    const game = titles[index];
    const current = games().find(t=>t.id===game?.id);
    if (current && current.title===game.title && current.system===game.system) play(current);
    else refresh();
  }

  page.libraryChanged = () => {
    if (active()===page) { refresh(); highlight(titles.length ? 1 : 3); }
  };
  page.pad = key => {
    if (key==='l'||key==='r') selectTab(state.group+(key==='l'?-1:1));
    else if (key==='select') search();
    else if (key==='a' && tabs.contains(document.activeElement)) document.activeElement.click();
    else if (key==='y') window.act('swap');
    else if (key==='x') { back(); active()?.querySelector('.cq-bell')?.click(); }
    else if (key==='up'||key==='down') highlight(document.activeElement===exit && titles.length ? 1 : 3);
    else if (['left','right','l2','r2'].includes(key)) {
      Sound.play('browse');
      move(key.startsWith('l') ? -1 : 1);
    } else return false;
    return true;
  };
  refresh();
  highlight(titles.length ? 1 : 3);
};

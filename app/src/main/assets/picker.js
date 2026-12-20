// A suggestion changes the artwork only. The Play button is the sole launch path.
window.PlayPicker = function ({profile, games, menu, highlight, back, play, preview, say}) {
  const filters = ['All', 'Recent', 'Unplayed', 'Favorites'];
  let filter = 0, deck = [], shown = null, total = 0;
  const rows = [
    ['Play', confirm, 'A'],
    ['Next pick', next, 'X'],
    ...filters.map((name, index) => [name, () => choose(index)])
  ];
  const page = menu('Play picker', rows, back, 0);
  const [start, another, ...rest] = page.querySelectorAll('button');
  const exit = rest.pop();
  const tabs = rest;
  page.classList.add('picker');
  const head = group('header', 'picker-head', page.querySelector('h2'), exit);
  const cover = group('div', 'picker-cover');
  cover.setAttribute('aria-hidden','true');
  const platform = document.createElement('small');
  const title = document.createElement('strong');
  const count = document.createElement('span');
  const info = group('div', 'picker-info', platform, title, count);
  info.setAttribute('aria-live', 'polite');
  page.replaceChildren(head, group('div', 'picker-filters', ...tabs),
    group('div', 'picker-main', cover, info), group('footer', 'picker-actions', start, another));

  function group(tag, className, ...children) {
    const node = document.createElement(tag);
    node.className = className;
    node.append(...children);
    return node;
  }

  function eligible() {
    const list = games();
    if (filter === 0) return list.slice();
    const ids = new Set(filter === 3 ? profile.favorites : profile.recent);
    if (filter === 2) {
      return list.filter(t => !ids.has(t.id) && !(profile.plays[t.id] > 0 || profile.playtime[t.id] > 0));
    }
    return list.filter(t => ids.has(t.id));
  }

  function choose(index) {
    filter = index;
    tabs.forEach((tab, i) => tab.setAttribute('aria-pressed', String(i === filter)));
    deck = [];
    next();
    highlight(shown ? 0 : filter + 2);
  }

  // Draw without replacement, including a no-repeat boundary between passes.
  function next() {
    if (!deck.length) {
      deck = eligible();
      total = deck.length;
    }
    let index = Math.floor(Math.random() * deck.length);
    if (deck.length > 1 && deck[index].id === shown?.id) index = (index + 1) % deck.length;
    shown = deck[index] || null;
    if (shown) {
      deck[index] = deck[deck.length - 1];
      deck.pop();
    }
    start.disabled = !shown;
    another.disabled = total <= 1;
    platform.textContent = shown?.system || filters[filter];
    title.textContent = shown?.title || (filter ? 'No matches' : 'No games yet');
    count.textContent = shown ? (total - deck.length) + ' of ' + total :
      filter ? 'Try another filter.' : 'Add games in Game library.';
    cover.textContent = shown?.title.slice(0, 2) || '…';
    const src = shown?.art;
    if (src && /^(blob:|data:image\/|https:\/\/appassets\.androidplatform\.net\/cover\/)/i.test(src)) {
      const image = document.createElement('img');
      image.alt = '';
      image.onerror = () => image.remove();
      image.src = src;
      cover.append(image);
    }
    preview(shown);
  }

  function confirm() {
    if (!shown) return;
    const live = games().find(t => t.id === shown.id);
    if (live && live.title === shown.title && live.system === shown.system) return play(live);
    choose(filter);
    say('Library updated. Check your new pick.');
  }

  page.pad = (key, i) => {
    if (key === 'x') another.click();
    else if (key === 'l' || key === 'r') tabs[(filter + (key === 'l' ? 3 : 1)) % 4].click();
    else if (key === 'left' || key === 'right') {
      if (i >= 2 && i <= 5) highlight(2 + (i - 2 + (key === 'left' ? 3 : 1)) % 4);
      else if (i < 2 && total > 1) highlight(1 - i);
    } else if (key === 'up' || key === 'down') {
      const levels = [6, i >= 2 && i <= 5 ? i : 2 + filter];
      if (shown) levels.push(i === 1 ? 1 : 0);
      const step = key === 'up' ? -1 : 1;
      highlight(levels[(levels.indexOf(i) + step + levels.length) % levels.length]);
    } else return false;
    return true;
  };
  page.libraryChanged = () => choose(filter);
  choose(0);
};

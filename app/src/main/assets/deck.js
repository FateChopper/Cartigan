// Only these stable tool IDs can appear in a saved profile.
// Glyphs and labels are built in. No imported profile text enters the SVGs.
window.Deck = (() => {
  const pages = [
    [
      {id:'find', label:'Game finder', color:'#1974c4', path:'M20 20l-5-5M17 10a7 7 0 1 1-14 0 7 7 0 0 1 14 0'},
      {id:'shelf', label:'Smart shelves', color:'#068975', path:'M3 6h4v13H3zM10 4h4v15h-4zM17 6l4 12M2 21h20'},
      {id:'desk', label:'Game desk', color:'#8250bd', path:'M5 3h11l4 4v14H4V3zM8 3v6h8V3M8 16h8'},
      {id:'music', label:'Music room', color:'#c24479', path:'M9 17V6l11-3v11M9 17a3.2 3 0 1 1-6.4 0 3.2 3 0 0 1 6.4 0M20 14a3.2 3 0 1 1-6.4 0 3.2 3 0 0 1 6.4 0'},
      {id:'journal', label:'Play journal', color:'#b26024', path:'M5 4h15v16H5Q3 20 3 18V6Q3 4 5 4M8 4v16M12 9h4m-4 4h3'},
      {id:'pad', label:'Controller lab', color:'#365eb0', path:'M8 6h8q4 0 5 5l1 6q-1 5-6-1H8q-5 6-6 1l1-6q1-5 5-5ZM6 11h4M8 9v4m7-1h.1m2-2h.1'},
      {id:'home', label:'Home style', color:'#187c78', path:'M2 11l10-9 10 9M5 9v12h5v-7h4v7h5V9'},
      {id:'theme', label:'Change theme', color:'#ab4d99', path:'M11 21A9 9 0 1 1 21 11q0 4-5 4h-2q-3 0-1 3t-2 3M7 10h.3m3-3h.3m4.5 1h.3'},
      {id:'display', label:'Display studio', color:'#40669e', path:'M3 3h18v10H3zM5 16h14v5H5z'}
    ],
    [
      {id:'picker', label:'Play picker', color:'#1376bf', path:'M4 3h16q1 0 1 2v14q0 2-2 2H5q-2 0-2-2V5q0-2 1-2ZM8 8h.2m7.8 0h.2M12 12h.2M8 16h.2m7.8 0h.2'},
      {id:'later', label:'Play later', color:'#d1602c', path:'M6 3h12q1 0 1 1v17l-7-5-7 5V4q0-1 1-1ZM9 9h6m-3-3v6'},
      {id:'check', label:'Library check', color:'#008e79', path:'M7 3h10v4H7zM7 5H4v16h16V5h-3M8 14l3 3 5-6'},
      {id:'layouts', label:'Layout slots', color:'#7053ab', path:'M3 4h18v16H3zM10 4v16m0-8h11'},
      {id:'grid', label:'Grid layout', color:'#4866b5', path:'M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z'},
      {id:'scene', label:'Scene studio', color:'#008da0', path:'M3 4h18v16H3zM3 17l6-7 6 7 3-3 3 3M16 9h.2'},
      {id:'widgets', label:'Widgets', color:'#b9548c', path:'M3 4h18v6H3zM3 14h7v6H3zM14 14h7v6h-7z'},
      {id:'emulators', label:'Emulators', color:'#43638a', path:'M5 5h14v14H5zM9 9h6v6H9zM8 2v3m8-3v3m-8 14v3m8-3v3M2 8h3m-3 8h3M19 8h3m-3 8h3'},
      {id:'tuner', label:'Audio tuner', color:'#a16d21', path:'M4 10v4m4-9v14m4-17v20m4-16v12m4-8v4'}
    ],
  ];
  const tools = new Map(pages.flat().map(tool => [tool.id, tool]));
  // Ribbon-only actions do not occupy a Console hub tile.
  tools.set('browser',{label:'Browser',color:'#1474b8',
    path:'M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0ZM3 12h18M12 3C7 7 7 17 12 21C17 17 17 7 12 3Z'});
  tools.set('search',{label:'Search library',color:'#007e76',
    path:'M4 5h16v14H4zM7 9h.1M10 9h.1M13 9h.1M16 9h.1M7 12h.1M10 12h.1M13 12h.1M16 12h.1M9 15h6'});
  tools.set('keyboard',{label:'Keyboard',color:'#007e76',path:'M2 5h20v14H2zM6 9h.1M10 9h.1M14 9h.1M18 9h.1M6 12h.1M10 12h.1M14 12h.1M18 12h.1M8 15h8'});
  function order(bank, saved) {
    const ids = pages[bank].map(tool => tool.id);
    return [...new Set([...saved.filter(id => ids.includes(id)), ...ids])];
  }
  function mark(button, id) {
    const {color, path} = tools.get(id);
    button.style.setProperty('--tile', color);
    const ns = 'http://www.w3.org/2000/svg';
    const svg = document.createElementNS(ns, 'svg');
    const line = document.createElementNS(ns, 'path');
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('aria-hidden', 'true');
    line.setAttribute('d', path);
    svg.append(line);
    button.prepend(svg);
  }
  function switcher(heading, bank, flip) {
    const button = document.createElement('button');
    const key = document.createElement('b');
    key.textContent = 'Y';
    button.className = 'deck-bank';
    button.setAttribute('aria-keyshortcuts','Y');
    button.setAttribute('aria-label', bank ? 'Show main tools' : 'Show library tools');
    button.append(key, bank ? 'Main  ‹' : 'Library  ›');
    button.onclick = flip;
    heading.append(button);
  }
  return {order, mark, switcher, get:id => tools.get(id)};
})();

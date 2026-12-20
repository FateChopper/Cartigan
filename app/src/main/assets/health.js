// Refresh this read-only snapshot after a scan, app change or return to the overview.
window.LibraryCheck = ({profile, games, apps, failures, menu, highlight, back, reveal, say}) => {
  const pageSize = 5;
  const fold = text => text.normalize('NFC').trim().replace(/\s+/gu, ' ').toLowerCase();
  const own = (map, key) => map && Object.prototype.hasOwnProperty.call(map, key) && map[key];

  // Match the collection labels shown on Home. Keep the original IDs in the
  // profile, even when a card is missing or another copy has the same name.
  const reconnect = 'Reconnect the game folder or check installed apps, then scan again.';
  const sources = [['Play later', profile.later], ['Home shortcuts', profile.pins]];
  for (const [key, collection] of Object.entries(profile.collections)) {
    if (!key.startsWith('set:') || typeof collection?.name !== 'string' || !Array.isArray(collection.ids)) continue;
    const label = own(profile.folders, key)?.label;
    sources.push([typeof label === 'string' && label.trim() ? label.slice(0, 32) : collection.name, collection.ids]);
  }

  function memberships(id) {
    const labels = [];
    if (profile.favorites.includes(id)) labels.push('Favorites');
    if (profile.recent.includes(id)) labels.push('Recent');
    for (const [label, ids] of sources) if (ids.includes(id)) labels.push(label);
    return labels.join(' · ');
  }

  function inspect() {
    const roms = games();
    const present = new Set(apps().map(app => app.id));
    const missing = [], matches = new Map();
    for (const game of roms) {
      present.add(game.id);
      if (!game.hasArt && !game.art && !own(profile.covers, game.id)) missing.push({game});
      const title = fold(game.title);
      if (!title) continue;
      const key = JSON.stringify([fold(game.system), title]);
      if (!matches.has(key)) matches.set(key, []);
      matches.get(key).push(game);
    }

    // Matching names can represent different editions or discs. Group, never merge.
    const duplicates = [];
    for (const group of matches.values()) {
      if (group.length < 2) continue;
      group.forEach((game, i) => duplicates.push({
        game, group, copy: i, detail: game.system + ' · ' + (i + 1) + '/' + group.length
      }));
    }
    // Count an unreachable title once even when several folders refer to it.
    const saved = new Set();
    for (const [, ids] of sources) {
      for (const id of ids) if (typeof id === 'string' && id && !present.has(id)) saved.add(id);
    }

    function unavailable(ids, label) {
      const results = [];
      ids.forEach((id, i) => {
        if (present.has(id)) return;
        // A raw identifier may contain a private storage path.
        const title = own(profile.metadata, id)?.title;
        results.push({
          id, title: typeof title === 'string' && title.trim() ? title : label + ' ' + (i + 1),
          detail: 'Unavailable'
        });
      });
      return results;
    }
    const groups = [
      ['Missing artwork', missing, 'Select a game to locate it in your library.'],
      ['Possible duplicates', duplicates, 'Choose a copy to compare files and saved folders. Every copy stays in your library.'],
      ['Unavailable favorites', unavailable(profile.favorites, 'Favorite'), reconnect],
      ['Unavailable recents', unavailable(profile.recent, 'Recent game'), reconnect],
      ['Missing from saved lists', unavailable([...saved], 'Saved title'), 'Check Play later, Home shortcuts and collections. Choose a title to see where it belongs.']
    ];
    if (failures) groups.push(['Unreadable covers', Array.from(failures, game => ({game})),
      'These indexed covers did not load. Select a title to reopen it in the library. Your artwork stays in place.']);
    return {total: roms.length, covered: roms.length - missing.length, groups};
  }

  function show(title, rows, exit, index, hint) {
    const section = menu(title, rows, exit, index, hint);
    section.classList.add('library-check');
    highlight(index);
    return section;
  }

  function overview(index = 0) {
    let snapshot = inspect();
    const rows = snapshot.groups.map(([label, entries, hint], i) => [
      label, () => listing(i, label, snapshot.groups[i][1], hint), String(entries.length)
    ]);
    const caption = ({total, covered}) => failures?.size ?
      covered + ' of ' + total + ' indexed · ' + failures.size + ' failed to load' :
      total ? covered + ' of ' + total + ' games have artwork' : 'No games loaded';
    const panel = show('Library check', rows, back, index, caption(snapshot));
    panel.classList.add('check-summary');
    panel.libraryChanged = () => overview(Math.max(0, [...panel.querySelectorAll('button')].indexOf(document.activeElement)));
    const track = document.createElement('span');
    track.className = 'check-track';
    track.setAttribute('aria-hidden', 'true');
    const description = panel.querySelector('p');
    description.append(track);
    // Update the text and underlying rows together. Keep the original buttons
    // so late SD card writes never steal controller focus or interrupt a tap.
    function paint() {
      const {total, covered, groups} = snapshot;
      description.firstChild.data = caption(snapshot);
      track.style.setProperty('--coverage', (total ? covered / total * 100 : 0) + '%');
      panel.querySelectorAll('button').forEach((button, i) => {
        if (!groups[i]) return;
        const count = groups[i][1].length;
        button.dataset.clear = String(!count);
        button.querySelector('small').textContent = String(count);
      });
    }
    panel.coverStatus = panel.importsChanged = () => {snapshot = inspect(); paint();};
    paint();
  }

  function listing(index, label, entries, hint) {
    const exit = () => overview(index);
    const pages = Math.max(1, Math.ceil(entries.length / pageSize));
    // Do not change the file under the cursor if Android replaces a list.
    function refresh() {
      exit();
      say('Library changed. Check the updated counts.');
    }
    function inspectCopy(group, copy, first) {
      const game = group[copy];
      const {folder, file} = RomBrowser.entry(game);
      const position = first + copy;
      const resume = () => page(Math.floor(position / pageSize), position % pageSize);
      const turn = direction => inspectCopy(group, (copy + direction + group.length) % group.length, first);
      const rows = [
        ['Show in library', () => games().includes(game) ? reveal(game) : refresh(), 'A'],
        ['Previous copy', () => turn(-1), 'L'],
        ['Next copy', () => turn(1), 'R']
      ];
      const locations = memberships(game.id);
      const panel = show(game.system + ' · Copy ' + (copy + 1) + ' of ' + group.length, rows, resume, 0,
        [game.title, folder + file, locations].filter(Boolean).join('\n'));
      panel.querySelector('p').style.whiteSpace = 'pre-line';
      panel.libraryChanged = refresh;
      panel.importsChanged = batch => {if (batch.metadata) refresh();};
      panel.pad = key => {
        if (key !== 'l' && key !== 'r') return false;
        turn(key === 'l' ? -1 : 1);
        return true;
      };
    }
    function page(number, focus = 0) {
      const first = number * pageSize;
      const rows = entries.slice(first, first + pageSize).map((entry, offset) => {
        const game = entry.game;
        const select = () => {
          if (!game) {
            const panel = show(entry.title, [], () => page(number, offset), 0,
              memberships(entry.id) + ' · ' + reconnect);
            panel.libraryChanged = refresh;
          } else if (entry.group) {
            inspectCopy(entry.group, entry.copy, first + offset - entry.copy);
          } else if (games().includes(game) && (label !== 'Unreadable covers' || failures.has(game))) reveal(game);
          else refresh();
        };
        return [game ? game.title : entry.title, select, entry.detail || game.system];
      });
      const turn = delta => page((number + pages + delta) % pages);
      if (pages > 1) rows.push(['Previous', () => turn(-1), 'L'], ['Next', () => turn(1), 'R']);
      const heading = pages > 1 ? label + ' · ' + (number + 1) + '/' + pages : label;
      const description = entries.length ? hint : 'No matches in this library.';
      const section = show(heading, rows, exit, focus, description);
      section.libraryChanged = refresh;
      // A removed entry must not silently select its neighbor. Return to
      // the affected category just as for a rescan of the ROM directory.
      section.importsChanged = batch => {
        const artwork = index === 0 || label === 'Unreadable covers';
        if ((artwork && batch.covers.size) || ((artwork || index === 1) && batch.metadata)) refresh();
      };
      section.pad = key => {
        if (pages === 1 || !['l', 'r', 'left', 'right'].includes(key)) return false;
        turn(key === 'l' || key === 'left' ? -1 : 1);
        return true;
      };
    }
    page(0);
  }

  overview();
};

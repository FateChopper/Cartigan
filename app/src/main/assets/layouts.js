// Store only the parts of Home that travel together. Undo belongs to this session.
(() => {
  'use strict';
  const history = new WeakMap();
  const limits = {};
  for (const mode of ['hand', 'tv']) {
    limits[mode + 'Carousel'] = null;
    for (const kind of ['Folders', 'Games']) {
      const key = mode + kind;
      limits[key + 'Cols'] = [key === 'handFolders' ? 2 : 3, 6];
      limits[key + 'Rows'] = [1, 5];
    }
  }

  function snapshot(source) {
    const data = source?.layout;
    if (!data || typeof data !== 'object' || Array.isArray(data)) return null;
    const copy = {layout:{}};
    for (const [key, range] of Object.entries(limits)) {
      if (!Object.prototype.hasOwnProperty.call(data, key)) continue;
      const value = data[key];
      if (range ? !Number.isInteger(value) || value < range[0] || value > range[1]
                : typeof value !== 'boolean') return null;
      copy.layout[key] = value;
    }
    for (const key of ['cleanHome', 'homeCounts', 'homeHints']) {
      if (typeof source[key] !== 'boolean') return null;
      copy[key] = source[key];
    }
    let remaining = 65536;
    for (const key of ['order', 'front', 'pins']) {
      const ids = source[key];
      if (!Array.isArray(ids) || ids.length > (key === 'pins' ? 3 : 4096)) return null;
      for (const id of ids) {
        if (typeof id !== 'string' || !id || id.length > 512 || /[\x00-\x1f]/.test(id)) return null;
        remaining -= id.length;
      }
      if (remaining < 0 || new Set(ids).size !== ids.length) return null;
      copy[key] = ids.slice();
    }
    return copy;
  }

  function nameOf(value) {
    if (typeof value !== 'string' || value.length > 96 || /[\x00-\x1f\x7f-\x9f\u202a-\u202e\u2066-\u2069]/.test(value)) return '';
    const name = value.trim().replace(/\s+/g, ' ').normalize('NFC');
    return Array.from(name).length <= 24 ? name : '';
  }

  function preview(button, state) {
    const pair = document.createElement('i');
    pair.className = 'ls-pair';
    pair.setAttribute('aria-hidden', 'true');
    for (const tv of [false, true]) {
      const dots = document.createElement('i');
      const carousel = state.layout[tv ? 'tvCarousel' : 'handCarousel'];
      const {cols, rows} = carousel ? {cols:3,rows:1} : Catalog.layout(state, tv, true);
      dots.className = carousel ? 'ls-strip' : 'ls-grid';
      dots.style.gridTemplateColumns = 'repeat(' + cols + ',1fr)';
      for (let i = 0; i < cols * rows; i++) dots.append(document.createElement('i'));
      pair.append(dots);
    }
    button.append(pair);
  }

  window.LayoutSlots = ({profile, menu, highlight, back, save, redraw, say, field}) => {
    const pack = profile.layoutSlots;
    const slots = [0, 1, 2].map(index => {
      const item = pack?.version === 1 && Array.isArray(pack.items) && pack.items[index];
      const name = nameOf(item?.name), state = snapshot(item?.state);
      return name && state ? {name, state} : null;
    });
    const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
    function apply(state) {
      // Preserve unrelated layout options but clear explicit dimensions saved as Auto.
      const layout = {...profile.layout};
      for (const key of Object.keys(limits)) delete layout[key];
      const copy = snapshot(state);
      Object.assign(profile, copy, {layout:Object.assign(layout, copy.layout)});
      save();
      redraw();
    }
    function restore(i) {
      const before = snapshot(profile), after = slots[i].state;
      if (!before) return say('Check your current grid and pins before restoring.');
      if (same(before, after)) return say('This layout is already active.');
      history.set(profile, {before, after});
      apply(after);
      list(i);
    }
    function undo() {
      const previous = history.get(profile);
      history.delete(profile);
      if (previous && same(previous.after, snapshot(profile))) apply(previous.before);
      list();
    }
    function write(i) {
      const prior = slots[i];
      const cancel = () => prior ? details(i) : list(i);
      field('Layout name', prior?.name || '', value => {
        const name = nameOf(value);
        if (!name) return say('Use 1 to 24 characters.');
        if (slots.some((s, n) => n !== i && s?.name.toLowerCase() === name.toLowerCase()))
          return say('That layout name is taken.');
        const state = snapshot(profile);
        if (!state) return say('Check your current grid and pins before saving.');
        function commit() {
          slots[i] = {name, state};
          profile.layoutSlots = {version:1, items:slots.slice()};
          save();
          list(i);
        }
        if (!prior) return commit();
        menu('Replace layout?', [['Cancel', cancel], ['Replace layout', commit]], cancel, 0,
          'Replace “' + prior.name + '” with the current Home layout?');
      }, cancel, 'Save both screens and TV in one slot.');
    }
    function details(i) {
      const {name, state} = slots[i];
      const summary = ['hand', 'tv'].map(mode => {
        const grid = type => (state.layout[mode + type + 'Cols'] ?? 'Auto') + ' × ' +
          (state.layout[mode + type + 'Rows'] ?? 2);
        const folders = state.layout[mode + 'Carousel'] ? 'Carousel' : grid('Folders') + ' folders';
        return (mode === 'tv' ? 'TV' : 'Handheld') + '   ' + folders + '  ·  ' + grid('Games') + ' games';
      });
      summary.push(state.front.length + ' pinned folders  ·  ' + state.pins.length + ' shortcuts');
      const page = menu(name, [['Restore layout', () => restore(i)], ['Save over slot', () => write(i)]],
        () => list(i), 0, summary.join('\n'));
      page.classList.add('ls-details');
    }
    function list(index = 0) {
      const active = snapshot(profile);
      const rows = slots.map((slot, i) => [
        slot?.name || 'Save current layout', () => slot ? details(i) : write(i),
        !slot ? 'Empty' : same(slot.state, active) ? 'Active' : ''
      ]);
      if (history.has(profile) && same(history.get(profile).after, active)) rows.push(['Undo restore', undo]);
      const page = menu('Layout slots', rows, back, index);
      page.classList.add('ls-slots');
      const keys = page.querySelectorAll('button');
      slots.forEach((slot, i) => {
        keys[i].dataset.slot = i + 1;
        if (slot) preview(keys[i], slot.state);
      });
      highlight(index);
    }
    list();
  };
})();

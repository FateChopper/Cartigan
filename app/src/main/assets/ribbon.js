// Saved choices are IDs only. All markup comes from the built-in tool deck.
window.Ribbon = (() => {
  const defaults = ['picker', 'music', 'browser', 'theme'];

  const options = [
    ['tint', 'Icon tint', ['Jewel', 'Ink', 'Lagoon', 'Indigo', 'Berry']],
    ['spacing', 'Spacing', ['Balanced', 'Wide', 'Compact']],
    ['size', 'Icon size', ['Standard', 'Large']],
    ['material', 'Material', ['Theme', 'Pearl', 'Graphite']],
    ['shape', 'Shape', ['Rail', 'Keys', 'Round']]
  ];

  // Older profiles contain just one shared style. Invalid overrides inherit it.
  function custom(profile) {
    const saved = profile.ribbonStyle?.byTheme?.[profile.theme];
    return saved && typeof saved === 'object' && !Array.isArray(saved) ? saved : null;
  }

  function appearance(profile) {
    const saved = custom(profile);
    const draft = {};
    for (const [key, , choices] of options) {
      const value = choices.includes(saved?.[key]) ? saved[key] : profile.ribbonStyle?.[key];
      draft[key] = choices.includes(value) ? value : choices[0];
    }
    return draft;
  }

  function sync(profile) {
    const {material, shape} = appearance(profile);
    document.documentElement.dataset.dock = material;
    document.documentElement.dataset.dockShape = shape;
  }

  function ids(profile) {
    const slots = Array.isArray(profile.ribbonSlots) ? profile.ribbonSlots : [];
    const used = new Set();
    const selected = defaults.map((_, i) => {
      const id = slots[i];
      if (!Deck.get(id) || used.has(id)) return null;
      used.add(id);
      return id;
    });
    const spare = defaults.filter(id => !used.has(id));
    return selected.map(id => id || spare.shift());
  }

  function render(profile) {
    if (profile.ribbonOn === false) return '';
    const keys = ids(profile).map((id, index) => {
      const {label, color, path} = Deck.get(id);
      return `<button data-act="ribbon" data-label="${label}" data-index="${index}" title="${label} (${index+1})" aria-keyshortcuts="${index+1}"
        aria-label="Shortcut ${label}" style="--tile:${color}">
        <svg aria-hidden="true" viewBox="0 0 24 24"><path d="${path}"/></svg></button>`;
    });
    const {tint, spacing, size, material, shape} = appearance(profile);
    return `<div class="home-ribbon" role="group" aria-label="Home shortcuts"
      data-tint="${tint}" data-spacing="${spacing}" data-size="${size}" data-material="${material}" data-shape="${shape}">${keys.join('')}</div>`;
  }

  function edit({profile, menu, save, redraw, back}) {
    const tools = [...Deck.order(0, []), ...Deck.order(1, []), 'search', 'keyboard', 'browser'];
    const slots = ids(profile);

    function show(title, rows, exit, index, marks, offset = 0) {
      const page = menu(title, rows, exit, index);
      page.classList.add('ribbon-options');
      const buttons = page.querySelectorAll('button');
      marks.forEach((id, i) => Deck.mark(buttons[i + offset], id));
    }

    function commit(index) {
      profile.ribbonSlots = slots.slice();
      sync(profile);
      save();
      redraw();
      overview(index);
    }

    function choose(i) {
      const rows = tools.map(id => {
        const old = slots.indexOf(id);
        const hint = old < 0 ? '' : old === i ? 'Selected' : 'Swap with ' + (old + 1);
        return [Deck.get(id).label, () => {
          if (old >= 0) slots[old] = slots[i];
          slots[i] = id;
          commit(i + 1);
        }, hint];
      });
      show('Shortcut ' + (i + 1), rows, () => overview(i + 1), tools.indexOf(slots[i]), tools);
    }

    function style(index, draft = appearance(profile), local = !!custom(profile)) {
      const rows = options.map(([key, label], i) => [label, () => cycle(i, 1), draft[key]]);
      const theme = profile.theme;
      const scope = () => local ? theme : 'Shared';
      const saveFor = rows.length;
      rows.push(['Save for', flipScope, scope()]);
      rows.push(['Apply', () => {
        // Saving a shared style returns only the current theme to the shared set.
        const byTheme = {...profile.ribbonStyle?.byTheme};
        if (local) byTheme[theme] = draft;
        else delete byTheme[theme];
        const shared = local ? profile.ribbonStyle : draft;
        profile.ribbonStyle = {...shared, byTheme};
        commit(index);
      }, 'Save']);
      const sources = Themes.names.filter(name => name !== theme &&
        custom({ribbonStyle:profile.ribbonStyle, theme:name}));
      if (sources.length) rows.push(['Copy style from', () => {
        const choices = sources.map(name => {
          const look = appearance({ribbonStyle:profile.ribbonStyle, theme:name});
          return [name, () => style(index, look, true), look.shape+' · '+look.material];
        });
        menu('Copy style from', choices, () => style(index, draft, local), 0,
          'Preview a saved style on '+theme+'. Choose Apply to keep it.');
      }, 'Preview']);
      const page = menu('Ribbon style', rows, () => overview(index), 0);
      page.classList.add('ribbon-style');
      const buttons = page.querySelectorAll('button');
      const preview = document.createElement('span');
      preview.className = 'ribbon-sample';
      preview.setAttribute('aria-hidden', 'true');
      Object.assign(preview.dataset, draft);
      for (const id of slots) {
        const item = document.createElement('i');
        Deck.mark(item, id);
        preview.append(item);
      }
      page.querySelector('h2').append(preview);

      function flipScope() {
        local = !local;
        buttons[saveFor].querySelector('small').textContent = scope();
      }

      function cycle(i, step) {
        const [key, , choices] = options[i];
        const next = (choices.indexOf(draft[key]) + step + choices.length) % choices.length;
        draft[key] = choices[next];
        preview.dataset[key] = draft[key];
        buttons[i].querySelector('small').textContent = draft[key];
      }

      page.pad = (key, i) => {
        if (i > saveFor || !['left','right'].includes(key)) return false;
        Sound.play('move');
        if (i === saveFor) flipScope();
        else cycle(i, key === 'left' ? -1 : 1);
        return true;
      };
    }

    function reset(index) {
      const backToRibbon = () => overview(index);
      const shortcuts = () => {
        slots.splice(0, slots.length, ...defaults);
        profile.ribbonOn = true;
      };
      const rows = [
        ['Keep current settings', backToRibbon],
        ['Reset shortcuts', () => {shortcuts();commit(0);}, 'Show ribbon'],
        ['Reset shared style', () => {
          profile.ribbonStyle = {byTheme:profile.ribbonStyle?.byTheme || {}};
          commit(0);
        }, 'Keep theme styles'],
        ['Reset everything', () => {
          shortcuts();
          profile.ribbonStyle = {};
          commit(0);
        }, 'All themes']
      ];
      menu('Restore defaults', rows, backToRibbon, 0,
        'Reset everything removes saved ribbon styles for every theme and restores the four shortcuts.');
    }

    function overview(index = 0) {
      const rows = [
        ['Show ribbon', () => {
          profile.ribbonOn = profile.ribbonOn === false;
          commit(0);
        }, profile.ribbonOn === false ? 'Off' : 'On'],
        ...slots.map((id, i) => ['Shortcut ' + (i + 1), () => choose(i), Deck.get(id).label]),
        ['Ribbon style', style, custom(profile) ? profile.theme : 'Shared'],
        ...(custom(profile) ? [['Use shared style', i => {
          delete profile.ribbonStyle.byTheme[profile.theme];
          commit(i - 1);
        }, profile.theme]] : []),
        ['Restore defaults', reset, 'Choose']
      ];
      show('Home ribbon', rows, back, index, slots, 1);
    }
    overview();
  }

  return {ids, render, edit, sync};
})();

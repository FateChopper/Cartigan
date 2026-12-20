// Shoulder navigation remembers a row per group for this profile, never across profiles.
(() => {
  const memories = new WeakMap();
  const labels = new Map([
    ['Home & appearance','Home'], ['Games & apps','Games'],
    ['Device & help','System'], ['Console tools','Tools']
  ]);

  window.NavigationTabs = ({page, rows, buttons, highlight, openHub, profile}) => {
    const headings = Array.from(page.querySelectorAll(':scope > h3'));
    if (!headings.length) return;
    const starts = headings.map(h => buttons.indexOf(h.nextElementSibling));
    const memory = memories.get(profile) || new Map();
    memories.set(profile, memory);
    const header = document.createElement('header');
    header.className = 'settings-header';
    const hub = document.createElement('button');
    hub.textContent = 'Open hub';
    hub.setAttribute('aria-label', 'Open Console hub (X)');
    hub.setAttribute('aria-keyshortcuts', 'X');
    hub.onclick = openHub;
    const strip = document.createElement('nav');
    strip.setAttribute('aria-label', 'Settings groups');
    header.append(page.querySelector('h2'), hub, strip);
    page.prepend(header);
    page.classList.add('with-tabs');

    let active = 0, marked = -1;
    const tabs = headings.map((heading, index) => {
      heading.id = 'settings-group-' + index;
      const button = document.createElement('button');
      button.textContent = labels.get(heading.textContent) || heading.textContent;
      button.setAttribute('aria-controls', heading.id);
      button.setAttribute('aria-current','false');
      button.onclick = () => jump(index);
      strip.append(button);
      return button;
    });

    function mark(index) {
      if (index < 0 || index >= rows.length) return;
      active = 0;
      while (active+1 < starts.length && starts[active+1] <= index) ++active;
      memory.set(active, rows[index][0]);
      if (marked === active) return;
      if (marked >= 0) tabs[marked].setAttribute('aria-current','false');
      tabs[active].setAttribute('aria-current','location');
      marked = active;
    }
    function jump(group) {
      const saved = memory.get(group);
      const start = starts[group];
      const end = starts[group + 1] ?? rows.length;
      const target = rows.findIndex(([name], i) => i >= start && i < end && name === saved);
      Sound.unlock();
      Sound.play('page');
      const row=target<0?start:target;
      highlight(row);
      const anchor=row===start?headings[group]:buttons[row];
      anchor.scrollIntoView({block:'start'});
    }

    // Leave Up/Down, confirms on list items and the existing X shortcut with the launcher.
    const previous = page.pad;
    page.pad = (key, i) => {
      const focused = document.activeElement;
      const inHeader = header.contains(focused);
      if (inHeader && key === 'a') { focused.click(); return true; }
      if (key === 'l' || key === 'r' || (inHeader && ['left', 'right'].includes(key))) {
        const step = key === 'l' || key === 'left' ? -1 : 1;
        const current = tabs.indexOf(focused);
        jump(((current < 0 ? active : current) + step + tabs.length) % tabs.length);
        return true;
      }
      return previous?.(key, i);
    };
    page.addEventListener('focusin', event => mark(buttons.indexOf(event.target)));
    mark(Math.max(0, buttons.findIndex(button => button.classList.contains('current'))));
  };
})();

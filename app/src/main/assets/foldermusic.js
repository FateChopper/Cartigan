// The assignment belongs to a stable folder key. A blank override follows the theme or main score.
(() => {
  'use strict';
  function override(profile, key) {
    if (!key || !Object.prototype.hasOwnProperty.call(profile.folders || {}, key)) return '';
    const name = profile.folders[key]?.track;
    return name !== 'Auto' && Sound.tracks.includes(name) ? name : '';
  }
  window.folderTrack = (profile, key) => override(profile, key) ||
    (Sound.tracks.includes(profile.track) ? profile.track : 'Auto');

  window.FolderMusic = ({profile, folder, menu, back, highlight, commit, activeKey}) => {
    // Use the same player for the main soundtrack and per-folder overrides.
    // An empty folder selection follows the main choice, including Auto.
    const main = folderTrack(profile);
    const options = folder ? ['', ...Sound.tracks.filter(name => name !== 'Auto')] : Sound.tracks;
    const initial = options.indexOf(folder ? override(profile, folder.key) : main);
    const selected = () => folderTrack(profile, activeKey());
    const enabled = () => !!(profile.music && profile.musicVolume > 0);
    let timer, auditioning = false, closed = false;
    const rows = options.map((track, n) => [track || 'Use main soundtrack', () => {
      if (!closed) commit(track);
    }, n === initial ? '✓' : '']);
    const page = menu(folder ? 'Folder music' : 'Soundtrack', rows, back, initial);
    const buttons = [...page.querySelectorAll('button')];
    const exit = buttons.pop();
    const make = (tag, name, ...children) => {
      const node = document.createElement(tag);
      node.className = name;
      node.append(...children);
      return node;
    };
    const sleeve = make('div', 'fm-art');
    sleeve.setAttribute('aria-hidden', 'true');
    const title = make('strong', 'fm-title');
    const state = make('small', 'fm-state');
    const label = make('small', 'fm-label', folder ? folder.label : 'Main soundtrack');
    const card = make('div', 'fm-card', label, sleeve, title, state);
    const list = make('div', 'fm-list', ...buttons);
    page.classList.add('fmusic');
    page.replaceChildren(make('div', 'fm-head', page.querySelector('h2'), exit), card, list);

    function restore() {
      clearTimeout(timer);
      if (auditioning) Sound.configure({track:selected()});
      auditioning = false;
    }
    page.onExit = () => {
      closed = true;
      restore();
    };
    function preview(index) {
      if (closed) return;
      clearTimeout(timer);
      const track = options[index] || main;
      const caption = track === 'Auto' ? 'Theme soundtrack' : track;
      function paint(name) {
        title.textContent = name;
        window.paintSleeve?.(sleeve, {track:name, index:Math.max(0, Sound.tracks.indexOf(name)-1)});
      }
      if (folder) state.textContent = enabled() ? 'A · Save for folder' : 'Music off · A saves';
      else state.textContent = enabled() ? 'A · Choose track' : profile.musicVolume ? 'A · Play and use' : 'Muted · A saves';
      paint(caption);
      if (!enabled()) return;
      // Only crossfade after the cursor settles. Exiting cancels even an unsounded preview.
      timer = setTimeout(() => {
        if (closed || document.hidden || !enabled() || !page.isConnected || document.activeElement !== buttons[index]) return;
        Sound.configure({track});
        auditioning = true;
        if (track === 'Auto') paint(Sound.nowPlaying());
      }, 140);
    }
    buttons.forEach((button, i) => {
      button.classList.remove('tb-sample');
      button.setAttribute('aria-pressed', String(i === initial));
      button.addEventListener('focus', () => preview(i));
    });
    exit.addEventListener('focus', () => {
      if (closed) return;
      restore();
      state.textContent = 'Back without saving';
    });
    page.scrollTop = 0;
    highlight(initial);
    if (!title.textContent) preview(initial);
    return page;
  };
})();

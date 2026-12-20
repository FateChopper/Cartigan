// The queue holds IDs only. Losing sight of a game never changes its place.
window.PlayLater = ({profile, games, menu, highlight, save, redraw, back, play, preview, say}) => {
  let index = 0;
  const queue = profile.later;
  const titleFor = id => games().find(game => game.id === id);

  function render() {
    if (!queue.length) {
      menu('Play later', [], back, 0, 'Press Y on a game and choose Save for later to start your queue.');
      return;
    }
    const rows = [
      ['Play', () => launch(index), 'A'],
      ['Play first', () => launch(0)],
      ['Previous', () => browse(-1), 'L'],
      ['Next', () => browse(1), 'R'],
      ['Earlier', i => move(index - 1, i)],
      ['Make first', i => move(0, i)],
      ['Later', i => move(index + 1, i)],
      ['Remove', remove]
    ];
    const page = menu('Play later', rows, back, 0);
    page.classList.add('later');
    const controls = [...page.querySelectorAll('button')];
    const [start, first, prev, next, up, front, down, discard, exit] = controls;

    prev.setAttribute('aria-label', 'Previous queued game');
    next.setAttribute('aria-label', 'Next queued game');

    function group(name, ...children) {
      const item = document.createElement('div');
      item.className = 'later-' + name;
      item.append(...children);
      return item;
    }
    const art = group('art'), status = group('status'), title = group('title');
    const info = group('info', status, title);
    info.setAttribute('aria-live', 'polite');
    page.replaceChildren(
      group('header', page.querySelector('h2'), discard, exit),
      group('display', prev, art, info, next),
      group('play', start, first),
      group('order', up, front, down)
    );

    function refresh(focus) {
      const game = titleFor(queue[index]);
      const slot = (index + 1) + ' / ' + queue.length;
      status.textContent = slot + ' · ' + (game?.system || 'Unavailable');
      title.textContent = game?.title || 'Reconnect your library';
      art.textContent = game?.title.slice(0, 2) || '…';
      if (/^(blob:|data:image\/|https:\/\/appassets\.androidplatform\.net\/cover\/)/i.test(game?.art)) {
        const image = document.createElement('img');
        image.alt = '';
        image.onerror = () => image.remove();
        image.src = game.art;
        art.append(image);
      }
      start.disabled = !game;
      first.disabled = !index || !titleFor(queue[0]);
      prev.disabled = next.disabled = queue.length < 2;
      up.disabled = front.disabled = index === 0;
      down.disabled = index === queue.length - 1;
      preview(game || null);
      highlight(controls[focus].disabled ? (game ? 0 : next.disabled ? 8 : 3) : focus);
    }

    function launch(position) {
      const game = titleFor(queue[position]);
      if (game) return play(game);
      refresh(0);
      say('Game unavailable. Reconnect your library.');
    }

    function browse(step, focus = step > 0 ? 3 : 2) {
      index = (index + step + queue.length) % queue.length;
      refresh(focus);
    }

    function move(to, focus) {
      if (to === index || to < 0 || to >= queue.length) return;
      const [id] = queue.splice(index, 1);
      queue.splice(to, 0, id);
      index = to;
      save();
      redraw();
      refresh(focus);
    }

    function remove() {
      const id = queue[index];
      const label = titleFor(id)?.title || 'Unavailable game ' + (index + 1);
      menu('Remove from queue?', [['Remove', () => {
        if (queue[index] === id) {
          queue.splice(index, 1);
          index = Math.max(0, Math.min(index, queue.length - 1));
          save();
          redraw();
        }
        render();
      }]], render, 1, label + ' · Your game and files stay in place.');
    }

    // Skip unavailable actions, including an offline first game.
    page.pad = (key, i) => {
      if (key === 'l' || key === 'r') {
        if (queue.length > 1) browse(key === 'l' ? -1 : 1, 0);
        return true;
      }
      if (!['up', 'down', 'left', 'right'].includes(key)) return false;
      const lines = [[7, 8], [2, 3], [0, 1], [4, 5, 6]]
        .map(line => line.filter(n => !controls[n].disabled)).filter(line => line.length);
      const row = lines.findIndex(line => line.includes(i));
      if (row < 0) return false;
      const source = lines[row], col = source.indexOf(i);
      const step = key === 'left' || key === 'up' ? -1 : 1;
      const target = lines[(row + step + lines.length) % lines.length];
      highlight(key === 'up' || key === 'down' ? target[Math.min(col, target.length - 1)] :
        source[(col + step + source.length) % source.length]);
      return true;
    };
    page.libraryChanged=()=>refresh(0);
    refresh(0);
  }
  render();
};

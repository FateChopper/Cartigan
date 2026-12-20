// The Home style menu and this panel use the same count preference.
window.FolderDisplay = (() => {
  const values = {
    folderCaption: ['Name + count', 'Name only', 'Art only'],
    folderFinish: ['Classic', 'Frost'],
    folderArt: ['Fan', 'Cover', 'Off'],
    folderNames: ['All', 'Focused', 'Off']
  };

  function open({profile, menu, preferences, group, index, back}) {
    const controls = [
      ['Finish', 'folderFinish'],
      ['Artwork', 'folderArt'],
      ['Names', 'folderNames'],
      ['Counts', 'homeCounts']
    ];
    const label = key => key === 'homeCounts' ? (profile[key] ? 'On' : 'Off') : profile[key];
    const rows = controls.map(([title,key], i) => [title, () => step(i, 1), label(key)]);
    const page = menu('Folder display', rows, back);
    page.classList.add('folder-display');
    const buttons = page.querySelectorAll('button');
    const sample = document.createElement('div');
    sample.className = 'fs-paper';
    sample.setAttribute('aria-hidden', 'true');
    sample.inert = true;
    page.append(sample);

    function paint() {
      if (!group) return;
      const tile = document.createElement('template');
      tile.innerHTML = folderPreviewTile(group, index);
      const folder = tile.content.firstElementChild;
      sample.style.setProperty('--tint', folder.style.getPropertyValue('--tint'));
      sample.replaceChildren(...folder.children);
      sample.querySelector('.ld-caption').hidden = profile.folderNames === 'Off';
    }

    function step(i, delta) {
      const key = controls[i][1];
      if (key === 'homeCounts') {
        profile.homeCounts = !profile.homeCounts;
      } else {
        const choices = values[key];
        profile[key] = choices[(choices.indexOf(profile[key]) + delta + choices.length) % choices.length];
      }
      preferences();
      buttons[i].querySelector('small').textContent = label(key);
      paint();
    }

    page.pad = (key, i) => {
      if (i >= controls.length || !['left','right'].includes(key)) return false;
      Sound.play('move');
      step(i, key === 'left' ? -1 : 1);
      return true;
    };
    paint();
  }

  return {values, open};
})();

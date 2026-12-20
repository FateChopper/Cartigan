// Service keys are collected by Android. Local previews never leave this tab.
window.Extras = (() => {
  const imports = new Map();

  function localPreview(game, context, parent, back) {
    const {menu, say, draw, valid} = context;
    const picker = document.createElement('input');
    picker.type = 'file';
    picker.accept = 'image/jpeg,image/png,image/webp';
    picker.onchange = async () => {
      const file = picker.files?.[0];
      if (!file || !parent.isConnected || !valid()) return;
      if (file.size > 12 * 1024 * 1024) return say('Choose a photo up to 12 MiB');
      if (!['image/jpeg','image/png','image/webp'].includes(file.type))
        return say('Choose a JPEG, PNG or WebP image');
      const url = URL.createObjectURL(file);
      const image = new Image();
      image.src = url;
      try { await image.decode(); }
      catch {
        URL.revokeObjectURL(url);
        if (parent.isConnected) say('Choose a readable JPEG, PNG or WebP image');
        return;
      }
      if (!parent.isConnected || !valid()) return URL.revokeObjectURL(url);

      let saved = false;
      function use() {
        if (!page.isConnected || !valid()) return;
        if (imports.has(game.id)) URL.revokeObjectURL(imports.get(game.id));
        imports.set(game.id, url);
        game.art = url;
        saved = true;
        back();
        draw?.();
        say('Cover applied for this preview');
      }
      const page = menu('Compare covers', [['Cancel',back],['Use cover',use]], back, 0, game.title);
      page.onExit = () => { if (!saved) URL.revokeObjectURL(url); };
      page.libraryChanged = back;
      const pair = document.createElement('div');
      pair.className = 'cover-pair';
      function column(src,label) {
        const item = document.createElement('figure'), art = new Image();
        art.src = src;
        art.alt = '';
        const caption = document.createElement('figcaption');
        caption.textContent = label;
        item.append(art,caption);
        pair.append(item);
      }
      if (/^(blob:|data:image\/)/i.test(game.art)) column(game.art,'Current');
      column(url,'New');
      page.querySelector('button').before(pair);
    };
    picker.click();
  }

  function artwork(game, context) {
    const {menu, field, service, details, native, say, valid} = context;
    if (!valid()) return menu('Library changed',[], details,0,'Select the title again to choose artwork.');
    const back = () => artwork(game, context);
    function choose() {
      if (!page.isConnected || !valid()) return;
      if (native) service('localArt', game);
      else localPreview(game,context,page,back);
    }
    const search = () => field('Search SteamGridDB', game.title, value => {
      if (!valid()) return back();
      if (!value || value === '.' || value === '..') return say('Enter a game title');
      back();
      service('art', {id: game.id, title: value});
    }, back, 'Only this search phrase goes to SteamGridDB. Remove region codes for broader results.');
    const rows = [['Choose a cover from device', choose, 'Offline']];
    if (native) rows.push(['Search SteamGridDB', search, 'Covers & wallpapers']);
    const page = menu('Artwork', rows, details, 0, game.title + (native
      ? ' · Artwork is copied into your profile. Original files stay unchanged.'
      : ' · Preview changes last until you reload. Online search is available on Android.'));
    page.libraryChanged = back;
  }
  return {artwork};
})();

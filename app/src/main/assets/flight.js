// The persistent grid owns selection. This layer carries only the visual handoff.
window.FolderFlight = (() => {
  const reduce = matchMedia('(prefers-reduced-motion: reduce)');
  const ease = 'cubic-bezier(.2,.74,.21,1)';
  let current;
  // Let a full handheld page travel together. Keep the selected game and
  // seven neighbors on denser layouts to bound compositor work.
  const returnLimit = count => count <= 12 ? count : 8;

  function cancel() {
    if (!current) return;
    const {layer, animations, outgoing, watchdog} = current;
    clearTimeout(watchdog);
    outgoing?.remove();
    current = null;
    for (const animation of animations) animation.cancel();
    layer.parentElement?.classList.remove('dealing');
    layer.remove();
  }
  // A resize can interrupt the flight after the pickup tap but before
  // contact. Normal capture and reversal already own the next sound.
  window.addEventListener?.('resize', () => {
    if (current) window.Sound?.cancelFolder?.();
    cancel();
  });

  function place(node, rect) {
    Object.assign(node.style, {
      left:rect.left+'px', top:rect.top+'px', width:rect.width+'px', height:rect.height+'px'
    });
  }
  function pocket(index) {
    const tile = document.querySelector('#home .ld-folder[data-index="'+index+'"]');
    const file = tile?.querySelector('.ld-file');
    if (!file) return null;
    let release;
    if (tile.style.getPropertyValue('--pull')) {
      // Capture the actual touched pose, but keep both direction changes
      // in the resting folder's coordinate system.
      release = {
        box:file.getBoundingClientRect(),
        flap:getComputedStyle(file.querySelector('.ld-pocket')).transform,
        covers:getComputedStyle(file.querySelector('.ld-samples')).translate
      };
      tile.style.removeProperty('--pull');
    }
    const rect = file.getBoundingClientRect();
    if (!rect.width || !rect.height) return null;
    const copy = document.createElement('div');
    copy.className = 'flight-pocket';
    copy.style.setProperty('--tint', tile.style.getPropertyValue('--tint'));
    const face = file.cloneNode(true);
    face.style.fontSize = rect.width / 10 + 'px';
    face.style.height = '100%';
    // Keep the live folder stamp, count and cover spacing at pickup.
    for (const [selector, props] of [
      ['.ld-badge', ['width','height']],
      ['.ld-pocket b', ['display','fontSize','lineHeight','padding','minWidth','minHeight','background','boxShadow']],
      ['.ld-samples', ['transform']]
    ]) {
      const source = file.querySelector(selector);
      if (!source) continue;
      const style = getComputedStyle(source);
      const target = face.querySelector(selector);
      for (const prop of props) target.style[prop] = style[prop];
    }
    copy.append(face);
    place(copy, rect);
    if (release) {
      const box = release.box;
      const scale = box.width / rect.width;
      const shift = box.top - rect.top + (box.height - rect.height) * .72;
      release.transform = 'translateY('+shift+'px) scale('+scale+')';
    }
    return {copy, rect, file, release};
  }
  function slots() {
    return Array.from(document.querySelectorAll('#home .ld-tray .ld-slot'))
      .map(tile => ({tile, rect:tile.getBoundingClientRect()}))
      .filter(({rect:r}) => r.right>0 && r.left<innerWidth && r.top<innerHeight && r.bottom>0);
  }
  // Read the live pose before Motion.clear() discards the outgoing frames.
  // Only the same folder can reverse, and no DOM node crosses this boundary.
  function pose(index, closing) {
    if (!current || current.index !== index || current.closing === closing ||
        !current.plane || document.hidden || reduce.matches) return null;
    const {copy, plane, cards, panel, tray, outgoing} = current;
    const style = el => getComputedStyle(el);
    const body = el => {
      const {opacity, transform} = style(el);
      return {opacity, transform};
    };
    const samples = style(copy.querySelector('.ld-samples'));
    const base = closing ? Number(style(panel).opacity) : 1;
    const cases = new Map();
    for (const [id, el] of cards) {
      const {translate, rotate, scale, opacity} = style(el);
      cases.set(id, {translate, rotate, scale, opacity:base * Number(opacity)});
    }
    const folders = closing ? outgoing : tray;
    return {
      copy:body(copy), plane:body(plane), cases,
      flap:style(copy.querySelector('.ld-pocket')).transform,
      samples:{translate:samples.translate, opacity:samples.opacity},
      folders:folders?.isConnected ? style(folders).opacity : 0
    };
  }

  // Take geometry before draw(). Never wait for a bitmap or block navigation.
  function capture(index, closing, pose) {
    cancel();
    if (document.hidden || reduce.matches || !Element.prototype.animate) return null;
    if (!closing) {
      const source = pocket(index);
      if (!source) return null;
      // Keep the outgoing sheet intact for the first few frames. Move the
      // old DOM after draw instead of decoding a second set of cover images.
      const old = document.querySelector('#home > .ld.ld-dual.ld-folders');
      if (old) source.old = old;
      return {...source, index, pose};
    }
    // Keep the chosen case even on a dense grid. Reuse its detached face,
    // including platform ink and initials for games with no cover image.
    // Measure in the same flat coordinate system as the incoming cards.
    // A selected card's resting 3D tilt changes its projected bounds.
    const surface = document.querySelector('#home > .ld.ld-dual.ld-games');
    surface?.classList.add('dealing');
    const visible = slots();
    const prints = visible.map(({tile}) => ({
      id:tile.dataset.id, face:tile.querySelector('.ld-cart'),
      hue:tile.style.getPropertyValue('--hue'),
      chosen:tile.classList.contains('chosen')
    })).filter(card => card.face)
      .sort((a,b) => Number(b.chosen)-Number(a.chosen)).slice(0,returnLimit(visible.length));
    for (const card of prints) card.rect = card.face.getBoundingClientRect();
    surface?.classList.remove('dealing');
    const panel = document.querySelector('#home .ld-dual .ld-workspace.is-open');
    return {prints, index, pose, bounds:panel?.getBoundingClientRect()};
  }
  function play(snapshot) {
    if (!snapshot) return false;
    const closing = !!snapshot.prints;
    const folder = closing ? pocket(snapshot.index) : snapshot;
    const surface = document.querySelector('#home > .ld');
    if (!folder || !surface) return false;
    const {copy, rect, release} = folder;
    if (!closing) surface.classList.add('dealing');
    const cards = closing ? snapshot.prints : slots();
    // Batch all geometry reads before scheduling any animations. Titles may
    // wrap onto two lines, so the button center need not be the case center.
    if (!closing) {
      for (const card of cards) {
        const face = card.tile.querySelector('.ld-cart');
        if (face && card.tile.closest('.ld-grid')) card.rect = face.getBoundingClientRect();
      }
    }
    const layer = document.createElement('div');
    layer.className = 'folder-flight';
    layer.setAttribute('aria-hidden', 'true');
    layer.append(copy);
    const animations = [];
    const pivot = snapshot.pose;
    current = {layer, animations, copy, closing, index:snapshot.index, cards:new Map()};
    const animate = (element, frames, duration, delay=0) => {
      const animation = element.animate(frames, {duration, delay, fill:'both'});
      animations.push(animation);
      return animation;
    };
    // One short easing segment returns each moving part to its destination.
    // The underlying buttons and their hit rectangles never participate.
    const settle = (el, start, end, ms) => animate(el, [{...start,easing:ease},end], ms);
    // The outgoing screen is already detached. Keep it outside the live
    // grid, remove all button semantics and make it invisible to hit testing.
    if (snapshot.old && !snapshot.old.isConnected) {
      const old = snapshot.old;
      old.inert = true;
      old.setAttribute('aria-hidden', 'true');
      old.classList.add('flight-outgoing');
      snapshot.file.style.visibility = 'hidden';
      old.querySelectorAll('[data-act]').forEach(button => button.removeAttribute('data-act'));
      old.querySelectorAll('[id]').forEach(node => node.removeAttribute('id'));
      old.querySelectorAll('.chosen').forEach(tile => tile.classList.remove('chosen'));
      old.querySelectorAll('.ld-tools,.ld-pins,.ld-status').forEach(part => part.style.visibility = 'hidden');
      surface.after(old);
      current.outgoing = old;
      const fade = animate(old, [{opacity:pivot?.folders ?? 1,scale:'1'}, {opacity:0,scale:'.955'}], 122);
      fade.onfinish = () => old.remove();
    }
    // Pivot the lip on its lower seam. Lift the prints independently of the shell.
    const x = rect.left + rect.width/2;
    const y = rect.top + rect.height*.34;
    const lift = Math.min(rect.height*.11, rect.top*.26);
    const bend = 'perspective(42em) rotateX(-36deg)';
    const raised = 'translateY(-'+lift+'px) scale(1.075)';
    const tucked = 'translateY(12%) scale(.9)';
    const size = closing ? 335 : 390;
    // Only one folder face may be visible while the grid fades back in.
    // Opacity preserves its layout, focus and hit target.
    if (closing) animate(folder.file, [{opacity:0}, {opacity:0}], size);
    const main = pivot ? settle(copy, pivot.copy, closing ?
      {opacity:1,transform:'none'} : {opacity:0,transform:tucked}, 244)
      : animate(copy, closing ? [
      {opacity:0, transform:tucked, easing:ease},
      {opacity:1, transform:raised, offset:.46, easing:ease},
      {opacity:1, transform:'none'}
    ] : [
      {opacity:1, transform:release?.transform || 'none', easing:ease},
      {opacity:1, transform:raised, offset:.32},
      {opacity:0, transform:tucked, offset:.47},
      // Older WebViews reject partial final keyframes.
      {opacity:0, transform:tucked}
    ], size);
    const flap = copy.querySelector('.ld-pocket');
    const samples = copy.querySelector('.ld-samples');
    const frames = [{transform:release?.flap || 'perspective(42em) rotateX(0deg)', easing:ease},{transform:bend}];
    const liftCards = [{translate:release?.covers || '0 0', opacity:1},{translate:'0 -23%',opacity:1,offset:.68},
      {translate:'0 -46%',opacity:0}];
    if (pivot) {
      settle(flap, {transform:pivot.flap}, frames[closing ? 0 : 1], 204);
      settle(samples, pivot.samples, liftCards[closing ? 0 : 2], 184);
    } else {
      animate(flap, closing ? frames.reverse() : frames, 160, closing ? 154 : 0);
      // Reverse playback preserves the lift timing, including the middle keyframe.
      animations.push(samples.animate(liftCards, {duration:196, delay:closing ? 55 : 8,
        fill:'both', direction:closing ? 'reverse' : 'normal', easing:'ease-in-out'}));
    }

    // The folder and tray exchange a tinted plane. Neither hit area ever moves.
    const panel = surface.querySelector('.ld-workspace');
    const box = closing ? snapshot.bounds : panel.getBoundingClientRect();
    if (surface.classList.contains('ld-dual') && box?.width && box.height) {
      const plane = document.createElement('div');
      plane.className = 'flight-plane';
      place(plane,box);
      plane.style.setProperty('--tint',copy.style.getPropertyValue('--tint'));
      layer.insertBefore(plane,copy);
      const folded = 'translate('+(rect.left-box.left)+'px,'+(rect.top-box.top)+'px) '+
        'scale('+rect.width/box.width+','+rect.height/box.height+')';
      current.plane = plane;
      current.panel = panel;
      if (pivot) {
        settle(plane, pivot.plane, {transform:closing ? folded : 'none', opacity:0}, 196);
      } else if (closing) {
        animate(plane, [
          {transform:'none',opacity:1,easing:'cubic-bezier(.46,.03,.59,.86)'},
          {transform:folded,opacity:.96,offset:.82},{transform:folded,opacity:0}
        ],235);
      } else {
        animate(plane, [
          {transform:folded,opacity:0,easing:'ease-out'},
          {transform:folded,opacity:.9,offset:.22,easing:'cubic-bezier(.32,.68,.31,1)'},
          {transform:'none',opacity:.74,offset:.8},
          {transform:'none',opacity:0}
        ],168);
        animate(panel, [{opacity:0},{opacity:1}],65,99);
      }
    } else if (!closing) animate(panel,[{opacity:0},{opacity:1}],135);
    if (closing) {
      const tray = surface.querySelector('.ld-tray');
      current.tray = tray;
      if (pivot) settle(tray, {opacity:pivot.folders}, {opacity:1}, 232);
      else animate(tray,[{opacity:0,easing:ease},{opacity:1}],188,130);
      for (const card of cards) {
        if (card.face.isConnected) continue;
        const print = document.createElement('div');
        print.className = 'flight-print';
        print.style.setProperty('--hue', card.hue);
        print.style.fontSize = card.rect.width / 10 + 'px';
        if (card.chosen) print.classList.add('lead');
        place(print, card.rect);
        print.append(card.face);
        layer.insertBefore(print,copy);
        card.tile = print;
      }
    }
    surface.append(layer);
    cards.forEach(({tile,rect:r,chosen,id}) => {
      if (!tile) return;
      // Move the sculpture or case, never the button. During a crossing
      // the finger still addresses the final grid cell underneath it.
      const face = closing ? tile : tile.querySelector('.ld-model,.ld-cart');
      if (!face) return;
      const lead = closing ? chosen : tile.classList.contains('chosen');
      const dx = x - r.left - r.width/2, dy = y - r.top - r.height/2;
      const distance = Math.hypot(dx/innerWidth,dy/innerHeight);
      const tilt = Math.max(-10, Math.min(10, -dx/innerWidth*24));
      const arc = Math.min(rect.height*.36, (distance+.15)*innerHeight*.12);
      const at = t => dx*t+'px '+(dy*t-4*arc*t*(1-t))+'px';
      const tucked = {translate:at(1), scale:'.32', rotate:tilt+'deg', opacity:0};
      const rest = {translate:'0 0', scale:'1', rotate:'0deg', opacity:1};
      // The selection reaches its place first and settles last on return.
      const stagger = lead ? 0 : Math.min(40, 13+Math.round(distance*36));
      const key = id ?? tile.dataset.id;
      if (lead || current.cards.size < returnLimit(cards.length)) current.cards.set(key, face);
      if (pivot) {
        const start = pivot.cases.get(key) ?? tucked;
        settle(face, start, closing ? tucked : rest, 174 + (closing ? 40-stagger : stagger));
        const label = !closing && tile.querySelector('.ld-caption');
        if (label) settle(label, {opacity:0}, {opacity:1}, 204);
      } else if (closing) {
        animate(face, [
          {...rest, easing:'cubic-bezier(.42,0,.66,.5)'},
          {translate:at(.46),scale:'.77',rotate:tilt*.65+'deg',opacity:1,offset:.58},
          {...tucked,opacity:.9,offset:.91}, tucked
        ],198,40-stagger);
      } else {
        const caption = tile.querySelector('.ld-caption');
        if (caption) animate(caption, [
          {opacity:0,translate:'0 9%',easing:ease},{opacity:1,translate:'0 0'}
        ], 110, 210+stagger);
        animate(face, [
          {...tucked,easing:'cubic-bezier(.2,.4,.51,.88)'},
          {translate:at(.36),scale:'.81',rotate:tilt*.48+'deg',opacity:1,offset:.34,easing:ease},
          {...rest,translate:'0 -2%',scale:lead?'1.028':'1.008',offset:.77,easing:'ease-in-out'},
          rest
        ],248,76+stagger);
      }
    });
    function finishFlight() {
      if (current?.layer === layer) cancel();
    }
    main.onfinish = main.oncancel = finishFlight;
    // Allow the compositor a few frames to finish normally. A stalled WebView
    // can drop animation events, so cleanup must not depend on another frame.
    current.watchdog = setTimeout(finishFlight, size + 48);
    return true;
  }
  return {pose, capture, play, cancel};
})();

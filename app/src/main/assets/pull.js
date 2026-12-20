// Direct manipulation is optional. All actions also work by tap and controller.
window.PocketPull = (() => {
  let drag, blocked, cancelHold;
  function stop(cancelled=true) {
    cancelHold?.();
    if (!drag) return;
    const {surface,hit,id} = drag;
    if (cancelled) blocked = hit;
    drag = null;
    surface.style.removeProperty('translate');
    surface.style.removeProperty('scale');
    hit.style.removeProperty('--pull');
    hit.classList.remove('pull-ready');
    if (hit.hasPointerCapture?.(id)) hit.releasePointerCapture(id);
  }

  function update(event) {
    if (!drag || drag.id !== event.pointerId) return;
    const d = drag;
    const dx = event.clientX - d.x;
    const dy = (event.clientY - d.y) * (d.opening ? -1 : 1);
    if (!d.active && Math.hypot(dx,dy) < 7) return;
    d.active = true;
    const travel = Math.max(0,dy) / d.threshold;
    d.ready = travel >= 1 && dy > Math.abs(dx);
    d.hit.classList.toggle('pull-ready',d.ready);
    if (!d.follow) return;
    const distance = Math.min(1.6, travel ** .78);
    if (d.opening) {
      d.hit.style.setProperty('--pull',String(distance));
    } else {
      d.surface.style.translate = '0 '+(distance*d.threshold*.62)+'px';
      d.surface.style.scale = String(1-distance*.047);
    }
  }

  function bind({canStart, motion, open, close, clearHold}) {
    cancelHold = clearHold;
    document.addEventListener('dragstart', event => {
      if (event.target.closest('.ld-folder')) event.preventDefault();
    });
    document.addEventListener('pointerdown', event => {
      if (drag) stop();
      if (event.isPrimary) blocked = null;
      if (!event.isPrimary || event.button !== 0) return;
      const hit = event.target.closest('.ld-dual .drawer-rail, .ld-dual .ld-grid .ld-folder');
      if (!hit) return;
      const opening = hit.classList.contains('ld-folder');
      if (!canStart(opening)) return;

      Motion.clear();
      const surface = opening ? hit.querySelector('.ld-file') : hit.closest('.ld-workspace');
      const threshold = opening ? Math.min(48,Math.max(23,surface.clientHeight*.38))
        : Math.min(76,Math.max(28,surface.clientHeight*.16));
      drag = {surface, hit, opening, threshold, id:event.pointerId, x:event.clientX, y:event.clientY,
        active:false, ready:false, follow:motion()};
      hit.setPointerCapture(event.pointerId);
    });
    document.addEventListener('pointermove', event => {
      update(event);
      if (drag?.active) clearHold();
    });
    document.addEventListener('pointerup', event => {
      if (drag?.id !== event.pointerId) return;
      update(event);
      const {active, ready, hit, opening} = drag;
      if (active) blocked = hit;
      // The action captures the last dragged pose before draw() clears it.
      // Also release if a menu intercepts the action or no draw is needed.
      try {
        if (ready && hit.isConnected && canStart(opening)) {
          if (opening) open(Number(hit.dataset.index));
          else close();
        }
      } finally {
        stop(false);
      }
    });
    // A gesture may still emit a synthetic click. A new primary pointer or
    // a keyboard press must remain immediately usable.
    document.addEventListener('click', event => {
      if (!blocked || !event.detail || !blocked.contains(event.target)) return;
      blocked = null;
      event.preventDefault();
      event.stopImmediatePropagation();
    },true);
    for (const name of ['pointercancel','lostpointercapture','visibilitychange'])
      document.addEventListener(name,stop);
    window.addEventListener?.('blur',stop);
    window.addEventListener?.('resize',stop);
  }
  return {bind, stop};
})();

// Narrow fallbacks for APIs missing on the original Android 10 WebView.
(() => {
  'use strict';
  function fallback(proto, key, value) {
    if (!(key in proto)) Object.defineProperty(proto, key, {value, configurable:true, writable:true});
  }
  for (const proto of [Array.prototype, String.prototype]) {
    fallback(proto, 'at', function (index) {
      const i = Math.trunc(Number(index) || 0);
      const offset = i < 0 ? this.length + i : i;
      return offset < 0 || offset >= this.length ? undefined : this[offset];
    });
  }
  fallback(Object, 'hasOwn', (obj, key) => Object.prototype.hasOwnProperty.call(obj, key));
  for (const proto of [Element.prototype, DocumentFragment.prototype]) {
    fallback(proto, 'replaceChildren', function (...items) {
      this.textContent = '';
      this.append(...items);
    });
  }
})();

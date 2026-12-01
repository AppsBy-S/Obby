// Utilidades comunes: acceso a la API de Tauri sin bundler (withGlobalTauri).
(function () {
  const T = window.__TAURI__;
  window.invoke = (cmd, args) => T.core.invoke(cmd, args || {});
  window.listen = (name, cb) => T.event.listen(name, (ev) => cb(ev.payload));
  // Sin menú contextual del webview.
  document.addEventListener('contextmenu', (e) => e.preventDefault());

  // Naranja base del muñeco y cálculo idéntico al filtro CSS hue-rotate()
  // (el que se aplica al sprite), para colorear el resto de la interfaz igual.
  window.OBBY_BASE = [0xf0, 0x70, 0x1e];
  window.obbyHueRotate = function (rgb, deg) {
    const a = deg * Math.PI / 180, c = Math.cos(a), s = Math.sin(a);
    const m = [
      0.213 + c * 0.787 - s * 0.213, 0.715 - c * 0.715 - s * 0.715, 0.072 - c * 0.072 + s * 0.928,
      0.213 - c * 0.213 + s * 0.143, 0.715 + c * 0.285 + s * 0.140, 0.072 - c * 0.072 - s * 0.283,
      0.213 - c * 0.213 - s * 0.787, 0.715 - c * 0.715 + s * 0.715, 0.072 + c * 0.928 + s * 0.072,
    ];
    const [r, g, b] = rgb;
    const out = [0, 1, 2].map((i) => Math.round(Math.min(255, Math.max(0, m[i * 3] * r + m[i * 3 + 1] * g + m[i * 3 + 2] * b))));
    return 'rgb(' + out.join(',') + ')';
  };
})();

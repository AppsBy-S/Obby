// Muñeco: dibuja la animación actual en un canvas a pocos fps y gestiona
// clic (abrir/cerrar renglón) y arrastre (mover y ajustar al anclaje).
(function () {
  const canvas = document.getElementById('c');
  const ctx = canvas.getContext('2d');

  let skin = null;          // { manifest, sheets: {nombre: Image} }
  let skinName = null;
  let scale = 4;
  let base = 'idle';        // idle | thinking
  let current = 'idle';     // animación que se está mostrando
  let frame = 0;
  let timer = null;
  let outcomeTimer = null;
  let visible = true;
  let saver = false;

  function frameSize() {
    return (skin && skin.manifest.frame_size) || 32;
  }

  function resize() {
    const px = frameSize() * scale;            // píxeles físicos
    const dpr = window.devicePixelRatio || 1;
    canvas.width = px;
    canvas.height = px;
    canvas.style.width = px / dpr + 'px';
    canvas.style.height = px / dpr + 'px';
    ctx.imageSmoothingEnabled = false;
    draw();
  }

  function draw() {
    if (!skin) return;
    const anim = skin.manifest.animations[current];
    const img = skin.sheets[anim.sheet];
    const f = frameSize();
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    if (img && img.complete) {
      ctx.imageSmoothingEnabled = false;
      ctx.drawImage(img, (frame % anim.frames) * f, 0, f, f, 0, 0, canvas.width, canvas.height);
    }
  }

  function paused() {
    return !visible || saver;
  }

  function stop() {
    if (timer) { clearTimeout(timer); timer = null; }
  }

  function tick() {
    timer = null;
    if (paused() || !skin) return;
    const anim = skin.manifest.animations[current];
    frame = (frame + 1) % anim.frames;
    draw();
    schedule();
  }

  function schedule() {
    stop();
    if (paused() || !skin) return;
    const anim = skin.manifest.animations[current];
    timer = setTimeout(tick, 1000 / anim.fps);
  }

  function play(name) {
    current = name;
    frame = 0;
    draw();
    schedule();
  }

  async function loadSkin(name) {
    const payload = await invoke('get_skin', { name });
    const sheets = {};
    await Promise.all(Object.entries(payload.sheets).map(([k, url]) => new Promise((res) => {
      const im = new Image();
      im.onload = im.onerror = () => res();
      im.src = url;
      sheets[k] = im;
    })));
    skin = { manifest: payload.manifest, sheets };
    skinName = name;
    resize();
    play(current);
  }

  function applyHue(hue) {
    canvas.style.filter = hue ? 'hue-rotate(' + hue + 'deg)' : '';
  }

  // --- eventos desde Rust
  listen('busy', (b) => {
    base = b ? 'thinking' : 'idle';
    if (!outcomeTimer) play(base);
  });
  listen('outcome', (ok) => {
    if (outcomeTimer) clearTimeout(outcomeTimer);
    play(ok ? 'success' : 'error');
    outcomeTimer = setTimeout(() => { outcomeTimer = null; play(base); }, 3500);
  });
  listen('appearance', async (a) => {
    scale = a.scale;
    applyHue(a.hue);
    if (a.skin !== skinName) await loadSkin(a.skin); else resize();
  });
  listen('visibility', (v) => { visible = v; frame = 0; draw(); schedule(); });
  listen('saver', (s) => { saver = s; frame = 0; draw(); schedule(); });

  // Cambio de DPI: volver a ajustar el canvas.
  let lastDpr = window.devicePixelRatio;
  window.addEventListener('resize', () => {
    if (window.devicePixelRatio !== lastDpr) lastDpr = window.devicePixelRatio;
    resize();
  });

  // --- clic y arrastre (solo eventos de puntero de esta ventana)
  let down = null;   // { sx, sy, x0, y0, dragging }
  let pending = null;
  let raf = 0;

  canvas.addEventListener('pointerdown', async (e) => {
    if (e.button !== 0) return;
    canvas.setPointerCapture(e.pointerId);
    down = { sx: e.screenX, sy: e.screenY, x0: null, y0: null, dragging: false };
    const d = down;
    const p = await invoke('sprite_pos');
    d.x0 = p.x; d.y0 = p.y;
  });

  canvas.addEventListener('pointermove', (e) => {
    if (!down) return;
    const dx = e.screenX - down.sx;
    const dy = e.screenY - down.sy;
    if (!down.dragging && Math.hypot(dx, dy) > 4) down.dragging = true;
    if (!down.dragging || down.x0 === null) return;
    const dpr = window.devicePixelRatio || 1;
    pending = { x: Math.round(down.x0 + dx * dpr), y: Math.round(down.y0 + dy * dpr) };
    if (!raf) {
      raf = requestAnimationFrame(() => {
        raf = 0;
        if (pending) { invoke('move_sprite', pending); pending = null; }
      });
    }
  });

  canvas.addEventListener('pointerup', async (e) => {
    if (e.button !== 0 || !down) return;
    const d = down;
    down = null;
    try { canvas.releasePointerCapture(e.pointerId); } catch (_) {}
    if (d.dragging) {
      if (raf) { cancelAnimationFrame(raf); raf = 0; }
      if (pending) { await invoke('move_sprite', pending); pending = null; }
      invoke('snap_sprite');
    } else {
      invoke('toggle_input');
    }
  });

  canvas.addEventListener('pointercancel', () => { down = null; });

  // --- arranque
  (async () => {
    const s = await invoke('get_settings');
    scale = s.scale;
    applyHue(s.hue);
    const rt = await invoke('runtime_state');
    visible = rt.visible;
    saver = rt.saver;
    base = rt.busy ? 'thinking' : 'idle';
    current = base;
    await loadSkin(rt.skin);
  })();
})();

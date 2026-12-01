// Panel de control: cada cambio se guarda al momento.
(function () {
  const $ = (id) => document.getElementById(id);
  let S = null; // ajustes actuales (los devuelve Rust)
  let SKINS = ['default'];

  // --- Color: la paleta y el resalte usan el mismo cálculo que el muñeco.
  const BASE = OBBY_BASE;
  const hueRotate = obbyHueRotate;
  (function paintPalette() {
    const stops = [];
    for (let d = 0; d <= 360; d += 15) stops.push(hueRotate(BASE, d) + ' ' + (d / 360 * 100).toFixed(2) + '%');
    $('hue').style.background = 'linear-gradient(to right, ' + stops.join(', ') + ')';
  })();
  function applyAccent(deg) {
    document.documentElement.style.setProperty('--accent', hueRotate(BASE, deg));
  }

  function msg(t) { $('account-msg').textContent = t || ''; }

  function render() {
    $('provider').value = S.provider;
    $('account').classList.toggle('hidden', S.provider !== 'claude');
    $('access').classList.toggle('hidden', S.provider !== 'claude');

    renderProfiles();

    if (document.activeElement !== $('workdir')) $('workdir').value = S.workdir;
    if (document.activeElement !== $('timeout')) $('timeout').value = S.timeout_secs;
    for (const b of document.querySelectorAll('#anchors button[data-a]')) {
      b.classList.toggle('on', b.dataset.a === S.anchor);
    }
    $('scale').value = S.scale;
    $('scale-label').textContent = 'x' + S.scale;
    $('hue').value = S.hue;
    applyAccent(S.hue);
    renderSkins();
  }

  async function save(patch) {
    const next = Object.assign({}, S, patch);
    try {
      S = await invoke('save_settings', { settings: next });
    } catch (e) { /* se mantiene el estado anterior */ }
    render();
  }

  async function reload() {
    S = await invoke('get_settings');
    const skins = await invoke('list_skins');
    SKINS = skins;
    $('autostart').checked = await invoke('get_autostart');
    render();
  }

  // --- proveedor
  (async () => {
    const providers = await invoke('get_providers');
    for (const p of providers) {
      const o = document.createElement('option');
      o.value = p.id; o.textContent = p.label;
      $('provider').appendChild(o);
    }
    await reload();
    refreshAllStatus();
    loadAccess();
  })();
  $('provider').addEventListener('change', async (e) => { await save({ provider: e.target.value }); refreshAllStatus(); loadAccess(); });

  // --- cuentas (perfiles)
  const status = {};     // id -> { state, email }
  let editing = null;    // id del perfil que se está renombrando
  let confirmDel = null; // id del perfil pendiente de confirmar borrado
  let pollTimer = null;

  function statusText(st) {
    if (!st) return ['Comprobando…', ''];
    if (st.state === 'ok') return ['● Sesión iniciada' + (st.email ? ' · ' + st.email : ''), 'ok'];
    if (st.state === 'none') return ['○ Sin sesión: pulsa «Iniciar sesión»', 'none'];
    if (st.state === 'no_cli') return ['Claude Code no está instalado en este equipo', 'bad'];
    return ['No se pudo comprobar la sesión', 'bad'];
  }

  function el(tag, cls, text) {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text !== undefined) e.textContent = text;
    return e;
  }

  function renderProfiles() {
    const box = $('profiles');
    box.innerHTML = '';
    for (const p of S.profiles) {
      const card = el('div', 'card' + (p.id === S.active_profile ? ' active' : ''));
      card.appendChild(el('span', 'radio'));

      if (editing === p.id) {
        const ed = el('div', 'edit');
        const inp = el('input'); inp.type = 'text'; inp.value = p.name;
        const ok = el('button', 'primary', 'Guardar');
        const cancel = el('button', '', 'Cancelar');
        ok.onclick = async (e) => {
          e.stopPropagation();
          try { S = await invoke('rename_profile', { id: p.id, name: inp.value }); editing = null; render(); }
          catch (err) { msg(String(err)); }
        };
        cancel.onclick = (e) => { e.stopPropagation(); editing = null; render(); };
        inp.onclick = (e) => e.stopPropagation();
        inp.onkeydown = (e) => { if (e.key === 'Enter') ok.click(); if (e.key === 'Escape') cancel.click(); };
        ed.append(inp, ok, cancel);
        card.appendChild(ed);
        box.appendChild(card);
        setTimeout(() => inp.focus(), 0);
        continue;
      }

      const info = el('div', 'info');
      info.appendChild(el('div', 'name', p.name));
      const [txt, cls] = statusText(status[p.id]);
      info.appendChild(el('div', 'status ' + cls, txt));
      const sk = el('div', 'skinsel');
      sk.appendChild(el('span', '', 'Sprite:'));
      const sel = el('select');
      const gen = el('option', '', 'General'); gen.value = ''; sel.appendChild(gen);
      for (const n of SKINS) { const o = el('option', '', n); o.value = n; sel.appendChild(o); }
      sel.value = SKINS.includes(p.skin) ? p.skin : '';
      sel.onclick = (e) => e.stopPropagation();
      sel.onchange = async (e) => {
        e.stopPropagation();
        try { S = await invoke('set_profile_skin', { id: p.id, skin: sel.value }); render(); }
        catch (err) { msg(String(err)); }
      };
      sk.appendChild(sel);
      info.appendChild(sk);
      card.appendChild(info);

      const actions = el('div', 'actions');
      if (confirmDel === p.id) {
        const yes = el('button', 'danger', '¿Eliminar?');
        const no = el('button', '', 'No');
        yes.onclick = async (e) => {
          e.stopPropagation();
          try { S = await invoke('delete_profile', { id: p.id }); confirmDel = null; render(); }
          catch (err) { msg(String(err)); }
        };
        no.onclick = (e) => { e.stopPropagation(); confirmDel = null; render(); };
        actions.append(yes, no);
      } else {
        const st = status[p.id];
        if (!st || st.state !== 'no_cli') {
          const login = el('button', st && st.state === 'ok' ? '' : 'primary', st && st.state === 'ok' ? 'Cambiar cuenta' : 'Iniciar sesión');
          login.onclick = (e) => { e.stopPropagation(); startLogin(p.id); };
          actions.appendChild(login);
        }
        const ren = el('button', 'icon', '✎');
        ren.title = 'Renombrar';
        ren.onclick = (e) => { e.stopPropagation(); editing = p.id; confirmDel = null; render(); };
        actions.appendChild(ren);
        if (p.id !== 'default') {
          const del = el('button', 'icon', '✕');
          del.title = 'Eliminar (la carpeta del disco no se borra)';
          del.onclick = (e) => { e.stopPropagation(); confirmDel = p.id; editing = null; render(); };
          actions.appendChild(del);
        }
      }
      card.appendChild(actions);
      card.onclick = async () => { if (p.id !== S.active_profile) { msg(''); await save({ active_profile: p.id }); loadAccess(); } };
      box.appendChild(card);
    }
  }

  async function refreshStatus(id) {
    status[id] = await invoke('profile_status', { id });
    if (S) renderProfiles();
    return status[id];
  }

  function refreshAllStatus() {
    if (!S || S.provider !== 'claude') return;
    for (const p of S.profiles) refreshStatus(p.id);
  }

  async function startLogin(id) {
    msg('');
    try {
      await invoke('login_profile', { id });
      msg('Se ha abierto una ventana y tu navegador: entra con tu cuenta de Claude. Esto se actualizará solo.');
    } catch (e) { msg(String(e)); return; }
    // Comprobar cada 4 s durante 3 minutos como máximo.
    if (pollTimer) clearInterval(pollTimer);
    let tries = 0;
    pollTimer = setInterval(async () => {
      tries++;
      const st = await refreshStatus(id);
      if ((st && st.state === 'ok') || tries >= 45) {
        clearInterval(pollTimer); pollTimer = null;
        if (st && st.state === 'ok') msg('¡Listo! Sesión iniciada.');
      }
    }, 4000);
  }

  $('btn-add').addEventListener('click', () => {
    msg('');
    $('add-name').value = ''; $('add-dir').value = '';
    $('form-add').classList.remove('hidden');
    $('btn-add').classList.add('hidden');
    $('add-name').focus();
  });
  function hideAdd() {
    $('form-add').classList.add('hidden');
    $('btn-add').classList.remove('hidden');
  }
  $('add-browse').addEventListener('click', async () => {
    const p = await invoke('pick_folder');
    if (p) $('add-dir').value = p;
  });
  $('add-cancel').addEventListener('click', hideAdd);
  $('add-name').addEventListener('keydown', (e) => { if (e.key === 'Enter') $('add-ok').click(); });
  $('add-ok').addEventListener('click', async () => {
    const name = $('add-name').value.trim();
    if (!name) { msg('Escribe un nombre para la cuenta.'); return; }
    try {
      S = await invoke('add_profile', { name, dir: $('add-dir').value.trim() });
      const added = S.profiles[S.profiles.length - 1];
      hideAdd();
      await save({ active_profile: added.id });
      loadAccess();
      status[added.id] = { state: 'none' };
      renderProfiles();
      startLogin(added.id);
    } catch (e) { msg(String(e)); }
  });

  // --- carpetas con acceso (permisos de Claude Code de la cuenta activa)
  function amsg(t) { $('access-msg').textContent = t || ''; }
  function renderAccess(list) {
    const box = $('access-list');
    box.innerHTML = '';
    if (!list.length) {
      box.appendChild(el('div', 'empty', 'Ninguna carpeta añadida todavía.'));
      return;
    }
    for (const d of list) {
      const row = el('div', 'folder');
      const path = el('span', 'path', d); path.title = d;
      const rm = el('button', '', 'Quitar');
      rm.onclick = async () => {
        try { renderAccess(await invoke('remove_access', { dir: d })); amsg(''); }
        catch (e) { amsg(String(e)); }
      };
      row.append(path, rm);
      box.appendChild(row);
    }
  }
  async function loadAccess() {
    if (!S || S.provider !== 'claude') return;
    try { renderAccess(await invoke('get_access')); amsg(''); }
    catch (e) { renderAccess([]); amsg(String(e)); }
  }
  $('access-add').addEventListener('click', async () => {
    const d = await invoke('pick_folder');
    if (!d) return;
    try { renderAccess(await invoke('add_access', { dir: d })); amsg('Listo: Claude ya puede usar esa carpeta.'); }
    catch (e) { amsg(String(e)); }
  });

  // --- carpeta de trabajo y tiempo
  $('workdir').addEventListener('change', (e) => save({ workdir: e.target.value.trim() }));
  $('workdir-browse').addEventListener('click', async () => {
    const p = await invoke('pick_folder');
    if (p) save({ workdir: p });
  });
  $('timeout').addEventListener('change', (e) => save({ timeout_secs: parseInt(e.target.value, 10) || 300 }));

  // --- aspecto
  for (const b of document.querySelectorAll('#anchors button[data-a]')) {
    b.addEventListener('click', () => save({ anchor: b.dataset.a }));
  }
  $('scale').addEventListener('input', (e) => { $('scale-label').textContent = 'x' + e.target.value; });
  $('scale').addEventListener('change', (e) => save({ scale: parseInt(e.target.value, 10) }));
  $('hue').addEventListener('input', (e) => applyAccent(parseInt(e.target.value, 10)));
  $('hue').addEventListener('change', (e) => save({ hue: parseInt(e.target.value, 10) }));
  $('hue-reset').addEventListener('click', () => save({ hue: 0 }));
  // --- pestañas
  for (const b of document.querySelectorAll('.tabs button')) {
    b.addEventListener('click', () => {
      for (const o of document.querySelectorAll('.tabs button')) o.classList.toggle('on', o === b);
      for (const t of document.querySelectorAll('.tab')) t.classList.toggle('hidden', t.id !== 'tab-' + b.dataset.tab);
      if (b.dataset.tab === 'skins') renderSkins();
    });
  }

  // --- skins: tarjetas con vista previa animada
  const skinCache = {};      // nombre -> { manifest, img }
  let confirmSkin = null;    // skin pendiente de confirmar borrado
  let previews = [];         // [{ canvas, name }]
  let rafId = 0;
  function smsg(t) { $('skin-msg').textContent = t || ''; }

  async function loadSkin(name) {
    if (skinCache[name]) return skinCache[name];
    const p = await invoke('get_skin', { name });
    const anim = p.manifest.animations.idle;
    const img = new Image();
    img.src = p.sheets[anim.sheet];
    await new Promise((r) => { img.onload = r; img.onerror = r; });
    return (skinCache[name] = { manifest: p.manifest, img });
  }

  function drawPreviews(t) {
    rafId = 0;
    if ($('tab-skins').classList.contains('hidden')) return;
    for (const pv of previews) {
      const sk = skinCache[pv.name];
      if (!sk) continue;
      const f = sk.manifest.frame_size || 32;
      const a = sk.manifest.animations.idle;
      const fr = Math.floor(t * a.fps / 1000) % a.frames;
      const ctx = pv.canvas.getContext('2d');
      ctx.imageSmoothingEnabled = false;
      ctx.clearRect(0, 0, pv.canvas.width, pv.canvas.height);
      ctx.drawImage(sk.img, fr * f, 0, f, f, 0, 0, pv.canvas.width, pv.canvas.height);
    }
    rafId = requestAnimationFrame(drawPreviews);
  }

  function renderSkins() {
    if (!S || $('tab-skins').classList.contains('hidden')) return;
    const grid = $('skin-grid');
    grid.innerHTML = '';
    previews = [];
    for (const n of SKINS) {
      const card = el('div', 'skin-card' + (S.skin === n ? ' active' : ''));
      const cv = el('canvas'); cv.width = 96; cv.height = 96;
      cv.style.filter = S.hue ? 'hue-rotate(' + S.hue + 'deg)' : '';
      card.appendChild(cv);
      previews.push({ canvas: cv, name: n });
      loadSkin(n).catch(() => {});
      card.appendChild(el('div', 'skin-name', n === 'default' ? 'Obby' : n));
      const tags = el('div', 'tags');
      if (S.skin === n) tags.appendChild(el('span', 'tag main', 'General'));
      for (const p of S.profiles) if (p.skin === n) tags.appendChild(el('span', 'tag', p.name));
      card.appendChild(tags);
      if (n !== 'default') {
        if (confirmSkin === n) {
          const row = el('div', 'confirm');
          const yes = el('button', 'danger', 'Borrar');
          const no = el('button', '', 'No');
          yes.onclick = async (e) => {
            e.stopPropagation();
            try {
              S = await invoke('delete_skin', { name: n });
              delete skinCache[n];
              confirmSkin = null;
              SKINS = await invoke('list_skins');
              smsg('Skin borrada.');
              render();
            } catch (err) { smsg(String(err)); }
          };
          no.onclick = (e) => { e.stopPropagation(); confirmSkin = null; renderSkins(); };
          row.append(yes, no);
          card.appendChild(row);
        } else {
          const del = el('button', 'del', '✕');
          del.title = 'Borrar esta skin';
          del.onclick = (e) => { e.stopPropagation(); confirmSkin = n; smsg(''); renderSkins(); };
          card.appendChild(del);
        }
      }
      card.onclick = () => { if (S.skin !== n) { smsg(''); save({ skin: n }); } };
      card.title = S.skin === n ? 'Skin general' : 'Usar como skin general';
      grid.appendChild(card);
    }
    const add = el('button', 'skin-card add-card');
    add.appendChild(el('span', 'plus', '+'));
    add.appendChild(el('span', '', 'Añadir skin…'));
    add.onclick = async () => {
      smsg('');
      try {
        const before = new Set(SKINS);
        SKINS = await invoke('import_skin');
        for (const k of Object.keys(skinCache)) if (before.has(k)) delete skinCache[k];
        smsg('Skin añadida.');
        render();
      } catch (e) { if (String(e)) smsg(String(e)); }
    };
    grid.appendChild(add);
    if (!rafId) rafId = requestAnimationFrame(drawPreviews);
  }

  // --- inicio con Windows
  $('autostart').addEventListener('change', async (e) => {
    try { e.target.checked = await invoke('set_autostart', { on: e.target.checked }); }
    catch (_) { e.target.checked = await invoke('get_autostart'); }
  });

  // Al volver al panel: recargar (el anclaje pudo cambiar arrastrando, o el
  // interruptor de Configuración > Inicio).
  window.addEventListener('focus', () => { if (S) { reload(); loadAccess(); if (!pollTimer) refreshAllStatus(); } });
})();

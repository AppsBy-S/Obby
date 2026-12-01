// Popup: renglón de entrada (con foco) o bocadillo de resultado (sin foco).
(function () {
  const input = document.getElementById('cmd');
  const bubble = document.getElementById('bubble');
  let closed = false;

  function close() {
    if (closed) return;
    closed = true;
    invoke('close_popup');
  }

  async function setupInput() {
    input.classList.remove('hidden');
    input.focus();
    const opened = Date.now();

    input.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') {
        e.preventDefault();
        const text = input.value.trim();
        if (text) invoke('submit_command', { text });
        close();
      } else if (e.key === 'Escape') {
        e.preventDefault();
        close();
      }
    });
    // Clic fuera => la ventana pierde el foco => se cierra.
    window.addEventListener('blur', () => {
      if (Date.now() - opened < 400) return; // blur espurio al abrir
      close();
    });
    window.addEventListener('focus', () => input.focus());
    // Salvaguarda: si Windows no nos dio el foco, no dejar un popup huérfano.
    setTimeout(() => {
      if (!document.hasFocus()) close();
      else input.focus();
    }, 600);
  }

  function setupBubble(ok) {
    bubble.textContent = ok ? 'Hecho' : 'Error, no se ha podido completar';
    if (!ok) bubble.classList.add('error');
    bubble.classList.remove('hidden');
    bubble.addEventListener('click', close);
    setTimeout(close, 3500);
  }

  (async () => {
    const s = await invoke('get_settings');
    document.documentElement.style.setProperty('--accent', obbyHueRotate(OBBY_BASE, s.hue));
    const cfg = await invoke('popup_config');
    document.body.classList.add('side-' + (cfg.side || 'right'));
    if (cfg.mode === 'input') setupInput();
    else setupBubble(cfg.ok);
  })();
})();

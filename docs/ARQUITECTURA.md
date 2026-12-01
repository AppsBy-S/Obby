# Arquitectura de Obby

Documento técnico para quien quiera entender o modificar el código.

## Tecnología

**Tauri 2** (Rust + WebView2) sin framework de front ni bundler: la interfaz son páginas HTML/JS/CSS estáticas en `src/`. Tauri da un binario pequeño, bandeja del sistema, ventanas transparentes e instalador NSIS. El sprite se pinta en un `<canvas>` con escalado de vecino más cercano y pocos fps.

## Identificadores

| Concepto | Valor |
|---|---|
| Producto / ejecutable | `Obby` / `obby.exe` |
| Identificador | `com.obby.desktop` |
| Datos de usuario | `%APPDATA%\com.obby.desktop\` (`settings.json`, `perfiles\`, `skins\`) |
| Inicio con Windows | valor `Obby` en `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` y `...\Explorer\StartupApproved\Run` |
| Instancia única | mutex `Local\Obby-single-instance` |

## Estructura del código

```
src/                     interfaz (sin bundler)
  common.js              acceso a la API de Tauri, cálculo de color (hue-rotate)
  sprite/                ventana del muñeco: canvas, animación, clic y arrastre
  popup/                 renglón de entrada y bocadillo de resultado
  panel/                 panel de control
src-tauri/src/
  main.rs                arranque, instancia única, setup, ciclo de vida
  state.rs               estado compartido (ajustes, cola, popup)
  settings.rs            ajustes persistentes y cuentas (perfiles)
  win.rs                 Win32 declarado a mano, anclajes, creación de ventanas
  commands.rs            comandos expuestos al front
  runner.rs              cola FIFO y worker
  providers/             trait Provider + Claude Code + Codex CLI
  access.rs              carpetas con acceso (permisos de Claude Code)
  skin.rs                skins (default embebida + skins de usuario)
  autostart.rs           Run + StartupApproved
  tray.rs                icono y menú de la bandeja
tools/                   generación de sprites y skins (Python + Pillow)
skins/default/           skin original incluida (se embebe en el binario)
```

## Ventanas

- **`sprite`** (siempre existe): transparente, sin bordes, siempre encima, sin barra de tareas. Estilos `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` para no robar el foco ni salir en Alt-Tab. Se muestra y oculta con `ShowWindow(SW_SHOWNOACTIVATE / SW_HIDE)`, siempre por la misma vía porque tao no conoce ese estado.
- **`popup-N`** (bajo demanda, una a la vez): renglón de entrada (necesita foco, solo `WS_EX_TOOLWINDOW`) o bocadillo (`WS_EX_NOACTIVATE`). Se destruye al cerrarse.
- **`panel`** (bajo demanda): ventana normal.

El muñeco y los popups se muestran cuando su página ya cargó (`runtime_state()` / `popup_config()`), para evitar un primer fotograma sin transparencia.

## Geometría

Todo en píxeles físicos sobre el **área de trabajo** del monitor (sin la barra de tareas). Ocho anclajes (esquinas, centros de los bordes) con un margen de 12 px lógicos. El tamaño del muñeco es `frame_size × escala` píxeles físicos, para que los píxeles sean enteros con cualquier DPI. Tras un cambio de DPI se vuelve a imponer el tamaño. El arrastre lo dirige el JS con Pointer Events (sin hooks ni consultas globales del ratón) y al soltar se ajusta al anclaje más cercano.

## Ejecución de órdenes

- **Cola FIFO**, una orden a la vez, en un hilo aparte (`runner.rs`). Dos órdenes en paralelo sobre la misma carpeta podrían pisarse.
- La orden va por **stdin** (evita problemas de comillas e inyección con el shim `claude.cmd`).
- **Claude Code**: `claude -p --output-format json --append-system-prompt <contexto>`. Éxito ⇔ código 0, sin timeout, `is_error == false`, `subtype` ausente o `"success"` y `permission_denials` vacío o ausente. El contexto (una sola línea, sin comillas dobles) indica las rutas reales de Escritorio, Documentos y Descargas (`SHGetKnownFolderPath`, pueden estar en OneDrive), la carpeta de trabajo y las carpetas con acceso, y pide buscar nombres aproximados con Glob/Read sin usar la terminal.
- **Codex CLI**: `codex exec --skip-git-repo-check -`. Éxito = código 0 y sin timeout.
- Tiempo máximo configurable; al superarlo se mata el árbol de procesos con `taskkill /T /F`.
- Nunca se usan opciones que salten permisos (`--dangerously-skip-permissions`, `--permission-mode`, `--allowedTools`…).

## Cuentas y permisos

- Cada cuenta es un perfil con su carpeta `CLAUDE_CONFIG_DIR` (vacía = `%USERPROFILE%\.claude`). La variable solo se pasa a los procesos hijos.
- Inicio de sesión: `claude auth login` en una consola nueva. Estado: `claude auth status --json` (`loggedIn`).
- «Carpetas que puede usar Claude» edita el `settings.json` de Claude Code de la cuenta activa: añade la carpeta a `permissions.additionalDirectories` y asegura `Read`, `Edit` y `Write` en `permissions.allow`, conservando el resto del archivo.
- Cada cuenta puede tener su propia skin; si no, se usa la skin general.

## Inicio con Windows

Se leen y escriben **Run** y **StartupApproved\Run** (REG_BINARY de 12 bytes: primer byte par = activado, impar = desactivado), para que el interruptor del panel y *Configuración > Aplicaciones > Inicio* coincidan. `Run` nunca se borra; al primer arranque queda desactivado. El desinstalador borra ambos valores (`src-tauri/installer-hooks.nsh`).

## Comandos y eventos

Comandos: `get_settings`, `save_settings`, `get_providers`, `add_profile`, `rename_profile`, `delete_profile`, `login_profile`, `profile_status`, `set_profile_skin`, `get_access`, `add_access`, `remove_access`, `pick_folder`, `get_autostart`, `set_autostart`, `list_skins`, `get_skin`, `import_skin`, `submit_command`, `toggle_input`, `close_popup`, `popup_config`, `sprite_pos`, `move_sprite`, `snap_sprite`, `runtime_state`.

Eventos de Rust: `busy`, `outcome`, `appearance`, `visibility`, `saver`.

## Rendimiento

En reposo solo existe la ventana del muñeco, con un único temporizador a pocos fps que se pausa del todo cuando Obby está oculto o Windows está en ahorro de energía (sondeo cada 30 s con `GetSystemPowerStatus`). WebView2 lanza procesos `msedgewebview2.exe` hijos de la app; es inherente a la tecnología.

## Limitaciones conocidas

- El renglón necesita tomar el foco para poder escribir.
- El modo ahorro de energía se detecta con hasta 30 s de retraso.
- Codex no informa de permisos denegados como Claude Code, así que con Codex el éxito solo depende del código de salida.

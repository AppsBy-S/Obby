# Obby

[English](README.en.md) Â· **EspaÃ±ol**

Obby es un muÃ±equito en pixel art que flota siempre encima de tus ventanas en Windows 10/11. Le haces clic, escribes una orden en un renglÃ³n y la orden se ejecuta en segundo plano con tu IA: **Claude Code** (por defecto, con tu propia cuenta) o **Codex CLI**. Obby solo contesta **Â«HechoÂ»** o **Â«Error, no se ha podido completarÂ»**.

Ejemplo: clic en Obby â†’ *Â«aÃ±ade a la carpeta de ideas de mi bÃ³veda de Obsidian una nota: Quiero queâ€¦Â»* â†’ Enter.

![Obby con el renglÃ³n de Ã³rdenes y el bocadillo Â«HechoÂ»](docs/img/obby.png)

<!-- TODO: sustituir por un GIF grabado en Windows (docs/img/demo.gif) -->

## CaracterÃ­sticas

- Siempre visible, sin bordes, transparente, sin icono en la barra de tareas y **sin robar el foco**.
- 8 posiciones de anclaje, arrastrar y soltar, varios monitores y escalas de pantalla.
- Ã“rdenes en segundo plano, en cola de una en una, con tiempo mÃ¡ximo configurable.
- **Varias cuentas de Claude** con inicio de sesiÃ³n desde el panel y un sprite distinto por cuenta.
- **Carpetas que puede usar Claude**: das acceso a las carpetas que quieras desde el panel y Claude entiende nombres aproximados (Â«la carpeta de ideasÂ» â†’ `04 Ideas`).
- Skins personalizables, tamaÃ±o y color.
- Pocos recursos: animaciÃ³n a pocos fps que se pausa al ocultarlo o en ahorro de energÃ­a.
- **Privacidad**: sin telemetrÃ­a, sin capturas de pantalla, sin leer el portapapeles, sin hooks globales de teclado o ratÃ³n, sin historial ni sonidos.

## Requisitos

Para **usar** Obby:

- Windows 10 u 11 con **WebView2** (incluido en Windows 11 y en Windows 10 actualizado).
- **[Claude Code](https://docs.claude.com/en/docs/claude-code)** instalado. En PowerShell:
  ```powershell
  irm https://claude.ai/install.ps1 | iex
  ```
  La sesiÃ³n se puede iniciar despuÃ©s desde el panel de Obby.
- Opcional: **Codex CLI** (`codex`) si quieres usarlo como proveedor.

Para **compilar** Obby:

- **Node.js** 18 o superior (incluye npm): <https://nodejs.org/>
- **Rust** con la toolchain MSVC: <https://rustup.rs/>
- **Visual Studio Build Tools** con la carga de trabajo Â«Desarrollo para el escritorio con C++Â».
- La **Tauri CLI** se instala sola con `npm install` (no hace falta instalarla aparte).
- Opcional: Python 3 + Pillow, solo para regenerar sprites o crear skins (`tools/`).

## InstalaciÃ³n

1. Descarga `Obby_x.y.z_x64-setup.exe` de la pÃ¡gina de [Releases](../../releases).
2. EjecÃºtalo. Se instala solo para tu usuario, **sin permisos de administrador**, y crea un acceso en el menÃº Inicio. El instalador no estÃ¡ firmado, asÃ­ que Windows SmartScreen puede avisar: Â«MÃ¡s informaciÃ³nÂ» > Â«Ejecutar de todas formasÂ».
3. Abre Obby. Aparece abajo a la derecha y su icono queda en la bandeja del sistema, junto al reloj (puede estar dentro de la flechita `^`).

Para desinstalar: *ConfiguraciÃ³n > Aplicaciones > Obby > Desinstalar*. Si marcas la casilla de borrar datos, tambiÃ©n se borran tus ajustes.

## Compilar desde el cÃ³digo

```bash
git clone https://github.com/AppsBy-S/obby.git
cd obby
npm install
```

- **Modo desarrollo** (abre Obby desde el cÃ³digo):
  ```bash
  npm run dev
  ```
- **Generar el instalador**:
  ```bash
  npm run build
  ```
  Queda en `src-tauri\target\release\bundle\nsis\Obby_x.y.z_x64-setup.exe`.

TambiÃ©n puedes hacer doble clic en **`compilar.bat`**: comprueba los requisitos, compila y deja el instalador en `salida\`.

La primera compilaciÃ³n tarda varios minutos y necesita Internet (descarga las dependencias de Rust y NSIS).

## Uso

1. **Inicia sesiÃ³n.** Clic izquierdo en el icono de la bandeja para abrir el panel. En Â«Cuenta de ClaudeÂ», pulsa **Â«Iniciar sesiÃ³nÂ»**: se abre el navegador para entrar con tu cuenta de Claude y la tarjeta pasa a Â«SesiÃ³n iniciadaÂ».
2. **Da acceso a tus carpetas.** En Â«Carpetas que puede usar ClaudeÂ», pulsa **Â«+ AÃ±adir carpetaâ€¦Â»** (por ejemplo, tu escritorio o tu bÃ³veda de Obsidian).
3. **Da Ã³rdenes.** Clic en Obby, escribe y pulsa **Enter**. **Escape** o un clic fuera cierran el renglÃ³n. Mientras trabaja, Obby pone cara de Â«pensandoÂ»; puedes seguir mandando Ã³rdenes, que se ejecutan de una en una.

### Panel de control

| OpciÃ³n | QuÃ© hace |
|---|---|
| Proveedor | Claude Code o Codex CLI |
| Cuenta de Claude | Una tarjeta por cuenta con su estado de sesiÃ³n. Clic en una tarjeta para usarla. Â«Iniciar sesiÃ³nÂ» / Â«Cambiar cuentaÂ», âœŽ renombrar, âœ• eliminar, desplegable Â«SpriteÂ» y Â«+ AÃ±adir otra cuentaÂ» |
| Carpeta de trabajo | Carpeta desde la que trabaja la IA (por defecto, tu carpeta personal) |
| Carpetas que puede usar Claude | Carpetas donde Claude puede leer y modificar archivos |
| Tiempo mÃ¡ximo por tarea | 10 a 3600 segundos (por defecto 300) |
| PosiciÃ³n | Las 4 esquinas, arriba y abajo en el centro, y el centro de los lados |
| TamaÃ±o | x1 a x8, sin suavizado |
| Color | Tono del muÃ±eco; tambiÃ©n cambia el color de resalte del panel y del renglÃ³n |
| Skins (pestaÃ±a) | Vista previa animada de cada skin; clic para usarla como general, âœ• para borrarla y Â«AÃ±adir skinâ€¦Â» |
| Iniciar con Windows | El mismo interruptor que *ConfiguraciÃ³n > Aplicaciones > Inicio* |

Los ajustes se guardan al momento en `%APPDATA%\com.obby.desktop\settings.json`.

<details>
<summary>Captura del panel</summary>

![Panel de control de Obby](docs/img/panel.png)

</details>

### Cuentas y permisos

- Cada cuenta guarda su sesiÃ³n y sus permisos en su propia carpeta de configuraciÃ³n de Claude Code (`CLAUDE_CONFIG_DIR`). La cuenta por defecto usa `%USERPROFILE%\.claude`.
- Obby **no salta permisos**: ejecuta `claude -p --output-format json` con la orden por stdin y nunca usa `--dangerously-skip-permissions` ni opciones parecidas. Si una orden necesita algo que no estÃ¡ permitido (por ejemplo, ejecutar comandos), termina en Â«ErrorÂ».
- Â«Carpetas que puede usar ClaudeÂ» aÃ±ade la carpeta a `permissions.additionalDirectories` y permite `Read`, `Edit` y `Write` en el `settings.json` de Claude Code de la cuenta marcada, sin tocar el resto del archivo.
- Con cada orden, Obby le indica a Claude dÃ³nde estÃ¡n de verdad tu Escritorio, Documentos y Descargas (aunque estÃ©n en OneDrive) y quÃ© carpetas tiene permitidas.

### Codex CLI

Con Codex, Obby ejecuta `codex exec --skip-git-repo-check -` y respeta su configuraciÃ³n de sandbox y aprobaciones (`%USERPROFILE%\.codex\config.toml`). El Ã©xito se decide por el cÃ³digo de salida: Codex no informa de los permisos denegados como Claude Code.

## Skins

Obby incluye una Ãºnica skin original. Puedes crear las tuyas (una carpeta con `skin.json` y cuatro tiras PNG) e instalarlas con Â«+ AÃ±adir skinâ€¦Â». Cada cuenta puede tener su propio sprite.

ðŸ‘‰ GuÃ­a completa: **[docs/SKINS.md](docs/SKINS.md)** (formato, hojas de sprites, herramientas de `tools/` y derechos de autor).

## Problemas frecuentes

| Problema | SoluciÃ³n |
|---|---|
| Siempre dice Â«ErrorÂ» | Abre el panel: la tarjeta de la cuenta debe decir Â«SesiÃ³n iniciadaÂ». Si dice Â«Claude Code no estÃ¡ instaladoÂ», instÃ¡lalo (ver Requisitos). |
| Â«ErrorÂ» al crear o editar archivos | Falta acceso a esa carpeta: aÃ±Ã¡dela en Â«Carpetas que puede usar ClaudeÂ». |
| Â«ErrorÂ» con tareas largas | Sube el tiempo mÃ¡ximo en el panel. |
| Dice Â«HechoÂ» pero no encuentro el archivo | Busca el nombre del archivo en tu carpeta personal. Indica la carpeta en la orden o aÃ±Ã¡dela a Â«Carpetas que puede usar ClaudeÂ». |
| No veo el icono de la bandeja | Pulsa la flechita `^` junto al reloj. |
| Obby no se ve | MenÃº de la bandeja > Â«Mostrar u ocultar muÃ±ecoÂ». |
| El renglÃ³n no aparece o se cierra solo | Windows no le dio el foco: vuelve a hacer clic en Obby. |
| No aparece en *ConfiguraciÃ³n > Inicio* | Abre Obby una vez; se registra al arrancar. |
| SmartScreen bloquea el instalador | Â«MÃ¡s informaciÃ³nÂ» > Â«Ejecutar de todas formasÂ». |
| `compilar.bat` dice que falta Node.js o Rust | InstÃ¡lalo, cierra la ventana y vuelve a abrir el `.bat`. |
| La primera compilaciÃ³n es muy lenta | Es normal. Las siguientes son mucho mÃ¡s rÃ¡pidas. |

## DocumentaciÃ³n

- [docs/SKINS.md](docs/SKINS.md): crear e instalar skins.
- [docs/ARQUITECTURA.md](docs/ARQUITECTURA.md): cÃ³mo estÃ¡ hecho por dentro.
- [docs/PRUEBAS.md](docs/PRUEBAS.md): lista de pruebas manuales.
- [CHANGELOG.md](CHANGELOG.md): cambios por versiÃ³n.

## Contribuir

Â¡Las contribuciones son bienvenidas! Lee [CONTRIBUTING.md](CONTRIBUTING.md). Para compartir una skin, usa la plantilla de issue Â«Compartir una skinÂ» (solo arte propio o con licencia que lo permita).

## Licencia

[MIT](LICENSE). Obby no estÃ¡ afiliado a Anthropic ni a OpenAI. Claude y Claude Code son marcas de Anthropic; Codex es una marca de OpenAI.

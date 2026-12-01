# Obby

[English](README.en.md) · **Español**

Obby es un muñequito en pixel art que flota siempre encima de tus ventanas en Windows 10/11. Le haces clic, escribes una orden en un renglón y la orden se ejecuta en segundo plano con tu IA: **Claude Code** (por defecto, con tu propia cuenta) o **Codex CLI**. Obby solo contesta **«Hecho»** o **«Error, no se ha podido completar»**.

Ejemplo: clic en Obby → *«añade a la carpeta de ideas de mi bóveda de Obsidian una nota: Quiero que…»* → Enter.

![Obby con el renglón de órdenes y el bocadillo «Hecho»](docs/img/obby.png)

<!-- TODO: sustituir por un GIF grabado en Windows (docs/img/demo.gif) -->

## Características

- Siempre visible, sin bordes, transparente, sin icono en la barra de tareas y **sin robar el foco**.
- 8 posiciones de anclaje, arrastrar y soltar, varios monitores y escalas de pantalla.
- Órdenes en segundo plano, en cola de una en una, con tiempo máximo configurable.
- **Varias cuentas de Claude** con inicio de sesión desde el panel y un sprite distinto por cuenta.
- **Carpetas que puede usar Claude**: das acceso a las carpetas que quieras desde el panel y Claude entiende nombres aproximados («la carpeta de ideas» → `04 Ideas`).
- Skins personalizables, tamaño y color.
- Pocos recursos: animación a pocos fps que se pausa al ocultarlo o en ahorro de energía.
- **Privacidad**: sin telemetría, sin capturas de pantalla, sin leer el portapapeles, sin hooks globales de teclado o ratón, sin historial ni sonidos.

## Requisitos

Para **usar** Obby:

- Windows 10 u 11 con **WebView2** (incluido en Windows 11 y en Windows 10 actualizado).
- **[Claude Code](https://docs.claude.com/en/docs/claude-code)** instalado. En PowerShell:
  ```powershell
  irm https://claude.ai/install.ps1 | iex
  ```
  La sesión se puede iniciar después desde el panel de Obby.
- Opcional: **Codex CLI** (`codex`) si quieres usarlo como proveedor.

Para **compilar** Obby:

- **Node.js** 18 o superior (incluye npm): <https://nodejs.org/>
- **Rust** con la toolchain MSVC: <https://rustup.rs/>
- **Visual Studio Build Tools** con la carga de trabajo «Desarrollo para el escritorio con C++».
- La **Tauri CLI** se instala sola con `npm install` (no hace falta instalarla aparte).
- Opcional: Python 3 + Pillow, solo para regenerar sprites o crear skins (`tools/`).

## Instalación

1. Descarga `Obby_x.y.z_x64-setup.exe` de la página de [Releases](../../releases).
2. Ejecútalo. Se instala solo para tu usuario, **sin permisos de administrador**, y crea un acceso en el menú Inicio. El instalador no está firmado, así que Windows SmartScreen puede avisar: «Más información» > «Ejecutar de todas formas».
3. Abre Obby. Aparece abajo a la derecha y su icono queda en la bandeja del sistema, junto al reloj (puede estar dentro de la flechita `^`).

Para desinstalar: *Configuración > Aplicaciones > Obby > Desinstalar*. Si marcas la casilla de borrar datos, también se borran tus ajustes.

## Compilar desde el código

```bash
git clone https://github.com/OBJeto-Project/obby.git
cd obby
npm install
```

- **Modo desarrollo** (abre Obby desde el código):
  ```bash
  npm run dev
  ```
- **Generar el instalador**:
  ```bash
  npm run build
  ```
  Queda en `src-tauri\target\release\bundle\nsis\Obby_x.y.z_x64-setup.exe`.

También puedes hacer doble clic en **`compilar.bat`**: comprueba los requisitos, compila y deja el instalador en `salida\`.

La primera compilación tarda varios minutos y necesita Internet (descarga las dependencias de Rust y NSIS).

## Uso

1. **Inicia sesión.** Clic izquierdo en el icono de la bandeja para abrir el panel. En «Cuenta de Claude», pulsa **«Iniciar sesión»**: se abre el navegador para entrar con tu cuenta de Claude y la tarjeta pasa a «Sesión iniciada».
2. **Da acceso a tus carpetas.** En «Carpetas que puede usar Claude», pulsa **«+ Añadir carpeta…»** (por ejemplo, tu escritorio o tu bóveda de Obsidian).
3. **Da órdenes.** Clic en Obby, escribe y pulsa **Enter**. **Escape** o un clic fuera cierran el renglón. Mientras trabaja, Obby pone cara de «pensando»; puedes seguir mandando órdenes, que se ejecutan de una en una.

### Panel de control

| Opción | Qué hace |
|---|---|
| Proveedor | Claude Code o Codex CLI |
| Cuenta de Claude | Una tarjeta por cuenta con su estado de sesión. Clic en una tarjeta para usarla. «Iniciar sesión» / «Cambiar cuenta», ✎ renombrar, ✕ eliminar, desplegable «Sprite» y «+ Añadir otra cuenta» |
| Carpeta de trabajo | Carpeta desde la que trabaja la IA (por defecto, tu carpeta personal) |
| Carpetas que puede usar Claude | Carpetas donde Claude puede leer y modificar archivos |
| Tiempo máximo por tarea | 10 a 3600 segundos (por defecto 300) |
| Posición | Las 4 esquinas, arriba y abajo en el centro, y el centro de los lados |
| Tamaño | x1 a x8, sin suavizado |
| Color | Tono del muñeco; también cambia el color de resalte del panel y del renglón |
| Skins (pestaña) | Vista previa animada de cada skin; clic para usarla como general, ✕ para borrarla y «Añadir skin…» |
| Iniciar con Windows | El mismo interruptor que *Configuración > Aplicaciones > Inicio* |

Los ajustes se guardan al momento en `%APPDATA%\com.obby.desktop\settings.json`.

<details>
<summary>Captura del panel</summary>

![Panel de control de Obby](docs/img/panel.png)

</details>

### Cuentas y permisos

- Cada cuenta guarda su sesión y sus permisos en su propia carpeta de configuración de Claude Code (`CLAUDE_CONFIG_DIR`). La cuenta por defecto usa `%USERPROFILE%\.claude`.
- Obby **no salta permisos**: ejecuta `claude -p --output-format json` con la orden por stdin y nunca usa `--dangerously-skip-permissions` ni opciones parecidas. Si una orden necesita algo que no está permitido (por ejemplo, ejecutar comandos), termina en «Error».
- «Carpetas que puede usar Claude» añade la carpeta a `permissions.additionalDirectories` y permite `Read`, `Edit` y `Write` en el `settings.json` de Claude Code de la cuenta marcada, sin tocar el resto del archivo.
- Con cada orden, Obby le indica a Claude dónde están de verdad tu Escritorio, Documentos y Descargas (aunque estén en OneDrive) y qué carpetas tiene permitidas.

### Codex CLI

Con Codex, Obby ejecuta `codex exec --skip-git-repo-check -` y respeta su configuración de sandbox y aprobaciones (`%USERPROFILE%\.codex\config.toml`). El éxito se decide por el código de salida: Codex no informa de los permisos denegados como Claude Code.

## Skins

Obby incluye una única skin original. Puedes crear las tuyas (una carpeta con `skin.json` y cuatro tiras PNG) e instalarlas con «+ Añadir skin…». Cada cuenta puede tener su propio sprite.

👉 Guía completa: **[docs/SKINS.md](docs/SKINS.md)** (formato, hojas de sprites, herramientas de `tools/` y derechos de autor).

## Problemas frecuentes

| Problema | Solución |
|---|---|
| Siempre dice «Error» | Abre el panel: la tarjeta de la cuenta debe decir «Sesión iniciada». Si dice «Claude Code no está instalado», instálalo (ver Requisitos). |
| «Error» al crear o editar archivos | Falta acceso a esa carpeta: añádela en «Carpetas que puede usar Claude». |
| «Error» con tareas largas | Sube el tiempo máximo en el panel. |
| Dice «Hecho» pero no encuentro el archivo | Busca el nombre del archivo en tu carpeta personal. Indica la carpeta en la orden o añádela a «Carpetas que puede usar Claude». |
| No veo el icono de la bandeja | Pulsa la flechita `^` junto al reloj. |
| Obby no se ve | Menú de la bandeja > «Mostrar u ocultar muñeco». |
| El renglón no aparece o se cierra solo | Windows no le dio el foco: vuelve a hacer clic en Obby. |
| No aparece en *Configuración > Inicio* | Abre Obby una vez; se registra al arrancar. |
| SmartScreen bloquea el instalador | «Más información» > «Ejecutar de todas formas». |
| `compilar.bat` dice que falta Node.js o Rust | Instálalo, cierra la ventana y vuelve a abrir el `.bat`. |
| La primera compilación es muy lenta | Es normal. Las siguientes son mucho más rápidas. |

## Documentación

- [docs/SKINS.md](docs/SKINS.md): crear e instalar skins.
- [docs/ARQUITECTURA.md](docs/ARQUITECTURA.md): cómo está hecho por dentro.
- [docs/PRUEBAS.md](docs/PRUEBAS.md): lista de pruebas manuales.
- [CHANGELOG.md](CHANGELOG.md): cambios por versión.

## Contribuir

¡Las contribuciones son bienvenidas! Lee [CONTRIBUTING.md](CONTRIBUTING.md). Para compartir una skin, usa la plantilla de issue «Compartir una skin» (solo arte propio o con licencia que lo permita).

## Licencia

[MIT](LICENSE). Obby no está afiliado a Anthropic ni a OpenAI. Claude y Claude Code son marcas de Anthropic; Codex es una marca de OpenAI.

# Obby

**English** Â· [EspaÃ±ol](README.md)

Obby is a tiny pixel-art buddy that floats on top of your windows on Windows 10/11. Click it, type an instruction in a single line, and it runs in the background with your AI: **Claude Code** (default, using your own account) or **Codex CLI**. Obby only replies **"Hecho"** (done) or **"Error, no se ha podido completar"** (error).

> The user interface is in Spanish.

Example: click Obby â†’ *"add a note to the ideas folder in my Obsidian vault: I wantâ€¦"* â†’ Enter.

![Obby with the command line and the "Hecho" bubble](docs/img/obby.png)

<!-- TODO: replace with a GIF recorded on Windows (docs/img/demo.gif) -->

## Features

- Always on top, borderless, transparent, no taskbar icon, and it **doesn't steal focus**.
- 8 anchor positions, drag and drop, multiple monitors and display scaling.
- Background instructions, queued one at a time, with a configurable timeout.
- **Multiple Claude accounts** with sign-in from the control panel and a different sprite per account.
- **Folders Claude can use**: grant access to any folder from the panel; Claude understands approximate names ("the ideas folder" â†’ `04 Ideas`).
- Custom skins, size and color.
- Lightweight: low-fps animation that pauses when hidden or in battery saver.
- **Privacy**: no telemetry, no screenshots, no clipboard access, no global keyboard/mouse hooks, no history, no sounds.

## Requirements

To **use** Obby:

- Windows 10 or 11 with **WebView2** (included in Windows 11 and up-to-date Windows 10).
- **[Claude Code](https://docs.claude.com/en/docs/claude-code)** installed. In PowerShell:
  ```powershell
  irm https://claude.ai/install.ps1 | iex
  ```
  You can sign in later from Obby's control panel.
- Optional: **Codex CLI** (`codex`) to use it as the provider.

To **build** Obby:

- **Node.js** 18+ (includes npm): <https://nodejs.org/>
- **Rust** with the MSVC toolchain: <https://rustup.rs/>
- **Visual Studio Build Tools** with the "Desktop development with C++" workload.
- The **Tauri CLI** is installed by `npm install` (no separate install needed).
- Optional: Python 3 + Pillow, only to regenerate sprites or create skins (`tools/`).

## Installation

1. Download `Obby_x.y.z_x64-setup.exe` from [Releases](../../releases).
2. Run it. It installs for the current user only, **without admin rights**, and adds a Start menu entry. The installer is not signed, so SmartScreen may warn you: "More info" > "Run anyway".
3. Open Obby. It appears at the bottom right, and its icon sits in the system tray next to the clock (maybe under the `^` arrow).

To uninstall: *Settings > Apps > Obby > Uninstall*. Tick the delete-data box to also remove your settings.

## Building from source

```bash
git clone https://github.com/AppsBy-S/obby.git
cd obby
npm install
```

- **Development mode**:
  ```bash
  npm run dev
  ```
- **Build the installer**:
  ```bash
  npm run build
  ```
  Output: `src-tauri\target\release\bundle\nsis\Obby_x.y.z_x64-setup.exe`.

Or double-click **`compilar.bat`**: it checks the requirements, builds, and copies the installer to `salida\`.

The first build takes several minutes and needs Internet access (Rust dependencies and NSIS are downloaded).

## Usage

1. **Sign in.** Left-click the tray icon to open the panel. Under "Cuenta de Claude", click **"Iniciar sesiÃ³n"**: your browser opens to sign in to Claude, and the card switches to "SesiÃ³n iniciada".
2. **Grant folder access.** Under "Carpetas que puede usar Claude", click **"+ AÃ±adir carpetaâ€¦"** (e.g. your desktop or your Obsidian vault).
3. **Give instructions.** Click Obby, type, press **Enter**. **Escape** or clicking elsewhere closes the line. While working, Obby shows a "thinking" animation; you can keep sending instructions, which run one at a time.

Settings are saved instantly to `%APPDATA%\com.obby.desktop\settings.json`.

### Accounts and permissions

- Each account keeps its session and permissions in its own Claude Code config folder (`CLAUDE_CONFIG_DIR`). The default account uses `%USERPROFILE%\.claude`.
- Obby **never bypasses permissions**: it runs `claude -p --output-format json` with the instruction on stdin and never uses `--dangerously-skip-permissions` or similar flags. If an instruction needs something that isn't allowed (e.g. running commands), it ends in "Error".
- "Carpetas que puede usar Claude" adds the folder to `permissions.additionalDirectories` and allows `Read`, `Edit` and `Write` in the selected account's Claude Code `settings.json`, leaving the rest of the file untouched.
- With each instruction, Obby tells Claude where your Desktop, Documents and Downloads really are (even inside OneDrive) and which folders it may use.

### Codex CLI

With Codex, Obby runs `codex exec --skip-git-repo-check -` and respects Codex's own sandbox and approval settings. Success is decided by the exit code: Codex doesn't report denied permissions the way Claude Code does.

## Skins

Obby ships with a single original skin. Create your own (a folder with `skin.json` and four PNG strips) and install it from the **Skins** tab ("AÃ±adir skinâ€¦"), where you also see every skin animated, pick the general one with a click and delete skins with âœ•. Each account can have its own sprite.

ðŸ‘‰ Full guide (Spanish): **[docs/SKINS.md](docs/SKINS.md)**: format, sprite sheets, the `tools/` scripts, and copyright.

## Troubleshooting

| Problem | Fix |
|---|---|
| Always "Error" | Open the panel: the account card must say "SesiÃ³n iniciada". If it says Claude Code isn't installed, install it (see Requirements). |
| "Error" when creating or editing files | The folder isn't allowed: add it under "Carpetas que puede usar Claude". |
| "Error" on long tasks | Increase the timeout in the panel. |
| "Hecho" but the file is nowhere to be found | Search your user folder for the file name. Name the folder in your instruction, or add it to the allowed folders. |
| No tray icon | Click the `^` arrow next to the clock. |
| Obby is hidden | Tray menu > "Mostrar u ocultar muÃ±eco". |
| SmartScreen blocks the installer | "More info" > "Run anyway". |
| The first build is very slow | That's normal; later builds are much faster. |

## Contributing

Contributions are welcome! See [CONTRIBUTING.md](CONTRIBUTING.md). To share a skin, use the "Compartir una skin" issue template (only your own art or art whose license allows it).

## License

[MIT](LICENSE). Obby is not affiliated with Anthropic or OpenAI. Claude and Claude Code are trademarks of Anthropic; Codex is a trademark of OpenAI.

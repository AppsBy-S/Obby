//! Proveedor Codex CLI: `codex exec --skip-git-repo-check -` (prompt por stdin).
//! Respeta la configuración de sandbox y aprobaciones del propio Codex
//! (~/.codex/config.toml). `--skip-git-repo-check` solo permite trabajar
//! fuera de un repositorio git (p. ej. una bóveda de Obsidian); no toca el
//! sandbox ni las aprobaciones.
//! Éxito = código de salida 0 y sin timeout.

use super::{appdata, find_exe, run_cli, Provider, RunCtx};

pub struct Codex;

impl Provider for Codex {
    fn id(&self) -> &'static str {
        "codex"
    }
    fn label(&self) -> &'static str {
        "Codex CLI"
    }
    fn run(&self, ctx: &RunCtx) -> bool {
        let Some(exe) = find_exe(
            &["codex.exe", "codex.cmd", "codex.bat"],
            &[appdata().join("npm").join("codex.cmd")],
        ) else {
            return false;
        };
        // CLAUDE_CONFIG_DIR no aplica a Codex.
        let ctx = RunCtx { prompt: ctx.prompt, workdir: ctx.workdir, timeout: ctx.timeout, env: Vec::new(), folders: Vec::new() };
        match run_cli(&exe, &["exec", "--skip-git-repo-check", "-"], &ctx) {
            Ok(r) => r.code == Some(0) && !r.timed_out,
            Err(_) => false,
        }
    }
}

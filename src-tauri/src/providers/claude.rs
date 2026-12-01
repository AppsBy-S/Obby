//! Proveedor Claude Code: `claude -p --output-format json`, prompt por stdin.
//! No se añade ninguna opción que conceda o salte permisos: se usan
//! exactamente los permisos que el usuario ya tenga configurados.

use super::{appdata, find_exe, home, run_cli, Provider, RunCtx};
use serde_json::Value;
use std::path::PathBuf;

/// Ruta del ejecutable de Claude Code (PATH o rutas habituales de instalación).
pub fn exe() -> Option<PathBuf> {
    find_exe(
        &["claude.exe", "claude.cmd", "claude.bat"],
        &[
            home().join(".local").join("bin").join("claude.exe"),
            appdata().join("npm").join("claude.cmd"),
        ],
    )
}

pub struct Claude;

impl Provider for Claude {
    fn id(&self) -> &'static str {
        "claude"
    }
    fn label(&self) -> &'static str {
        "Claude Code"
    }
    fn run(&self, ctx: &RunCtx) -> bool {
        let Some(exe) = exe() else {
            return false;
        };
        let context = context(ctx);
        match run_cli(
            &exe,
            &["-p", "--output-format", "json", "--append-system-prompt", &context],
            ctx,
        ) {
            Ok(r) => r.code == Some(0) && !r.timed_out && parse_ok(&r.stdout),
            Err(_) => false,
        }
    }
}

/// Contexto que se añade al prompt de sistema de Claude Code en cada orden:
/// dónde están de verdad las carpetas del usuario y cómo interpretar nombres
/// aproximados. No concede ni cambia permisos. Va en una sola línea y sin
/// comillas dobles para que también funcione a través del shim claude.cmd.
fn context(ctx: &RunCtx) -> String {
    let mut t = String::from(
        "Estas ordenes llegan desde Obby, un asistente de escritorio de Windows. \
         El usuario escribe ordenes breves y no puede responder preguntas: haz la tarea directamente. \
         Carpetas reales del usuario en este equipo (usa estas rutas, pueden estar dentro de OneDrive):",
    );
    for (name, path) in crate::win::user_folders() {
        t.push_str(&format!(" {name}: {path};"));
    }
    t.push_str(&format!(" Carpeta de trabajo: {}.", ctx.workdir.display()));
    if !ctx.folders.is_empty() {
        t.push_str(" Carpetas a las que el usuario te ha dado acceso:");
        for f in &ctx.folders {
            t.push_str(&format!(" {f};"));
        }
    }
    t.push_str(
        " Cuando el usuario nombre una carpeta o un archivo de forma aproximada \
         (por ejemplo «la carpeta de ideas» para «04 Ideas»), buscala dentro de esas carpetas \
         con las herramientas Glob y Read, sin usar comandos de terminal, y usa la coincidencia mas clara.",
    );
    t
}

/// Decide el éxito por la salida estructurada (no por el texto).
pub fn parse_ok(stdout: &str) -> bool {
    let Ok(v) = serde_json::from_str::<Value>(stdout.trim()) else {
        return false;
    };
    let obj = match v {
        Value::Array(items) => match items
            .into_iter()
            .rev()
            .find(|o| o.get("type").and_then(|t| t.as_str()) == Some("result"))
        {
            Some(o) => o,
            None => return false,
        },
        o @ Value::Object(_) => o,
        _ => return false,
    };
    let is_error_false = obj.get("is_error").and_then(|b| b.as_bool()) == Some(false);
    let subtype_ok = match obj.get("subtype") {
        None => true,
        Some(s) => s.as_str() == Some("success"),
    };
    let denials_ok = match obj.get("permission_denials") {
        None | Some(Value::Null) => true,
        Some(Value::Array(a)) => a.is_empty(),
        Some(_) => false,
    };
    is_error_false && subtype_ok && denials_ok
}

#[cfg(test)]
mod tests {
    use super::parse_ok;

    #[test]
    fn success() {
        assert!(parse_ok(r#"{"type":"result","subtype":"success","is_error":false,"result":"ok","permission_denials":[]}"#));
        assert!(parse_ok(r#"{"type":"result","is_error":false}"#));
    }

    #[test]
    fn failures() {
        assert!(!parse_ok(r#"{"type":"result","subtype":"success","is_error":true,"result":"Not logged in"}"#));
        assert!(!parse_ok(r#"{"type":"result","subtype":"error_max_turns","is_error":false}"#));
        assert!(!parse_ok(r#"{"type":"result","subtype":"success","is_error":false,"permission_denials":[{"tool_name":"Write"}]}"#));
        assert!(!parse_ok("Hecho, todo bien"));
        assert!(!parse_ok(""));
    }

    #[test]
    fn array_form() {
        assert!(parse_ok(r#"[{"type":"system"},{"type":"result","subtype":"success","is_error":false}]"#));
        assert!(!parse_ok(r#"[{"type":"system"}]"#));
    }
}

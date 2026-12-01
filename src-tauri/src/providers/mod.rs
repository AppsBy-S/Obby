//! Proveedores de IA. Para añadir uno nuevo: implementar `Provider` en un
//! archivo propio y registrarlo en `all()`.
//!
//! Un futuro proveedor por API guardaría su clave en el Administrador de
//! credenciales de Windows, nunca en texto plano. (No implementado: solo la
//! interfaz.)

pub mod claude;
pub mod codex;

use serde::Serialize;
use std::io::{Read, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub struct RunCtx<'a> {
    pub prompt: &'a str,
    pub workdir: &'a Path,
    pub timeout: Duration,
    /// Variables de entorno SOLO para el proceso hijo.
    pub env: Vec<(String, String)>,
    /// Carpetas a las que el usuario ha dado acceso (para darle contexto a la IA).
    pub folders: Vec<String>,
}

pub trait Provider: Send + Sync {
    fn id(&self) -> &'static str;
    fn label(&self) -> &'static str;
    /// true = éxito
    fn run(&self, ctx: &RunCtx) -> bool;
}

#[derive(Serialize)]
pub struct ProviderInfo {
    pub id: &'static str,
    pub label: &'static str,
}

pub fn all() -> Vec<Box<dyn Provider>> {
    vec![Box::new(claude::Claude), Box::new(codex::Codex)]
}

pub fn get(id: &str) -> Option<Box<dyn Provider>> {
    all().into_iter().find(|p| p.id() == id)
}

pub fn list() -> Vec<ProviderInfo> {
    all()
        .iter()
        .map(|p| ProviderInfo { id: p.id(), label: p.label() })
        .collect()
}

pub struct CliResult {
    pub code: Option<i32>,
    pub stdout: String,
    pub timed_out: bool,
}

/// Busca el ejecutable en PATH (en el orden de `names`) y en rutas extra.
pub fn find_exe(names: &[&str], extra: &[PathBuf]) -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            for n in names {
                let p = dir.join(n);
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }
    extra.iter().find(|p| p.is_file()).cloned()
}

fn kill_tree(pid: u32) {
    let _ = Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(crate::win::CREATE_NO_WINDOW)
        .status();
}

/// Ejecuta la CLI sin ventana, con el prompt por stdin y tiempo máximo.
pub fn run_cli(program: &Path, args: &[&str], ctx: &RunCtx) -> Result<CliResult, String> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .current_dir(ctx.workdir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(crate::win::CREATE_NO_WINDOW);
    for (k, v) in &ctx.env {
        cmd.env(k, v);
    }
    let mut child = cmd.spawn().map_err(|e| e.to_string())?;

    // stdin: escribir y cerrar (drop) desde un hilo.
    if let Some(mut stdin) = child.stdin.take() {
        let text = ctx.prompt.to_string();
        std::thread::spawn(move || {
            let _ = stdin.write_all(text.as_bytes());
        });
    }
    // stdout: leer completo en otro hilo.
    let (tx, rx) = mpsc::channel();
    if let Some(mut out) = child.stdout.take() {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = out.read_to_end(&mut buf);
            let _ = tx.send(buf);
        });
    }

    let start = Instant::now();
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break Some(st),
            Ok(None) => {}
            Err(_) => break None,
        }
        if start.elapsed() >= ctx.timeout {
            timed_out = true;
            kill_tree(child.id());
            let _ = child.kill();
            break child.wait().ok();
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    let stdout = rx
        .recv_timeout(Duration::from_secs(3))
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default();
    Ok(CliResult {
        code: status.and_then(|s| s.code()),
        stdout,
        timed_out,
    })
}

pub fn home() -> PathBuf {
    PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default())
}

pub fn appdata() -> PathBuf {
    PathBuf::from(std::env::var("APPDATA").unwrap_or_default())
}

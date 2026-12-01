//! Comandos expuestos al front (invoke).

use crate::settings::{Profile, Settings};
use crate::skin::{self, SkinPayload};
use crate::state::{AppState, PopupCfg};
use crate::win;
use serde::Serialize;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::atomic::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

fn millis() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0)
}

#[derive(Serialize, Clone)]
pub struct Appearance {
    pub scale: u32,
    pub hue: i32,
    pub skin: String,
}

pub fn emit_appearance(app: &AppHandle) {
    let s = app.state::<AppState>().settings();
    let _ = app.emit("appearance", Appearance { scale: s.scale, hue: s.hue, skin: s.effective_skin() });
}

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Settings {
    state.settings()
}

#[tauri::command]
pub async fn save_settings(app: AppHandle, settings: Settings) -> Result<Settings, String> {
    let st = app.state::<AppState>();
    let (old, new) = {
        let mut cur = st.settings.lock().unwrap();
        let old = cur.clone();
        let mut n = settings;
        // Estos campos solo los cambia la app por otras vías.
        n.profiles = old.profiles.clone();
        n.monitor_x = old.monitor_x;
        n.monitor_y = old.monitor_y;
        n.visible = old.visible;
        if !n.profiles.iter().any(|p| p.id == n.active_profile) {
            n.active_profile = old.active_profile.clone();
        }
        n.sanitize();
        *cur = n.clone();
        (old, n)
    };
    st.save();
    let skin_changed = old.effective_skin() != new.effective_skin();
    if old.scale != new.scale || skin_changed || old.anchor != new.anchor {
        win::close_popup(&app);
        win::place_sprite(&app);
    }
    if old.scale != new.scale || skin_changed || old.hue != new.hue {
        emit_appearance(&app);
    }
    Ok(new)
}

#[tauri::command]
pub fn get_providers() -> Vec<crate::providers::ProviderInfo> {
    crate::providers::list()
}

fn slug(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect();
    let s = s.trim_matches('-').to_string();
    if s.is_empty() { "perfil".into() } else { s.chars().take(32).collect() }
}

#[tauri::command]
pub fn add_profile(state: State<AppState>, name: String, dir: String) -> Result<Settings, String> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("Falta el nombre".into());
    }
    let id = format!("p{}", millis());
    let dir = if dir.trim().is_empty() {
        state
            .config_dir
            .join("perfiles")
            .join(format!("{}-{}", slug(&name), millis()))
    } else {
        std::path::PathBuf::from(dir.trim())
    };
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    {
        let mut s = state.settings.lock().unwrap();
        s.profiles.push(Profile { id, name, config_dir: dir.to_string_lossy().into_owned(), skin: String::new() });
        s.sanitize();
    }
    state.save();
    Ok(state.settings())
}

#[tauri::command]
pub fn rename_profile(state: State<AppState>, id: String, name: String) -> Result<Settings, String> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("Falta el nombre".into());
    }
    {
        let mut s = state.settings.lock().unwrap();
        if let Some(p) = s.profiles.iter_mut().find(|p| p.id == id) {
            p.name = name;
        }
    }
    state.save();
    Ok(state.settings())
}

/// No borra la carpeta del disco.
#[tauri::command]
pub fn delete_profile(state: State<AppState>, id: String) -> Result<Settings, String> {
    if id == "default" {
        return Err("El perfil predeterminado no se puede eliminar".into());
    }
    {
        let mut s = state.settings.lock().unwrap();
        s.profiles.retain(|p| p.id != id);
        if s.active_profile == id {
            s.active_profile = "default".into();
        }
        s.sanitize();
    }
    state.save();
    Ok(state.settings())
}

/// Abre una consola que lanza directamente el inicio de sesión de Claude Code
/// (`claude auth login`, que abre el navegador) con la carpeta del perfil.
/// La ruta del perfil va por variable de entorno, no por argumentos.
#[tauri::command]
pub fn login_profile(state: State<AppState>, id: String) -> Result<(), String> {
    let s = state.settings();
    let p = s.profiles.iter().find(|p| p.id == id).ok_or("Perfil no encontrado")?;
    let exe = crate::providers::claude::exe()
        .ok_or("Claude Code no está instalado en este equipo")?;
    let mut cmd = Command::new("cmd");
    cmd.raw_arg(format!(
        "/C start \"Obby - Iniciar sesion en Claude\" cmd /C \"\"{}\" auth login & echo. & echo Puedes cerrar esta ventana. & pause\"",
        exe.display()
    ))
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .creation_flags(win::CREATE_NO_WINDOW);
    if !p.config_dir.trim().is_empty() {
        cmd.env("CLAUDE_CONFIG_DIR", &p.config_dir);
    }
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[derive(Serialize)]
pub struct ProfileStatus {
    /// "ok" (sesión iniciada) | "none" (sin sesión) | "no_cli" | "unknown"
    pub state: String,
    pub email: Option<String>,
}

/// Estado de la sesión de un perfil (`claude auth status --json`).
#[tauri::command]
pub async fn profile_status(app: AppHandle, id: String) -> ProfileStatus {
    let s = app.state::<AppState>().settings();
    let unknown = ProfileStatus { state: "unknown".into(), email: None };
    let Some(p) = s.profiles.iter().find(|p| p.id == id) else { return unknown };
    let Some(exe) = crate::providers::claude::exe() else {
        return ProfileStatus { state: "no_cli".into(), email: None };
    };
    let mut env = Vec::new();
    if !p.config_dir.trim().is_empty() {
        env.push(("CLAUDE_CONFIG_DIR".to_string(), p.config_dir.clone()));
    }
    let dir = crate::providers::home();
    let ctx = crate::providers::RunCtx {
        prompt: "",
        workdir: &dir,
        timeout: std::time::Duration::from_secs(20),
        env,
        folders: Vec::new(),
    };
    let Ok(r) = crate::providers::run_cli(&exe, &["auth", "status", "--json"], &ctx) else {
        return unknown;
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(r.stdout.trim()) else {
        return unknown;
    };
    let logged = v.get("loggedIn").and_then(|b| b.as_bool());
    let email = ["email", "emailAddress", "accountEmail"]
        .iter()
        .find_map(|k| v.get(*k).and_then(|e| e.as_str()))
        .or_else(|| v.get("account").and_then(|a| a.get("email")).and_then(|e| e.as_str()))
        .map(|e| e.to_string());
    match logged {
        Some(true) => ProfileStatus { state: "ok".into(), email },
        Some(false) => ProfileStatus { state: "none".into(), email: None },
        None => unknown,
    }
}

#[tauri::command]
pub async fn pick_folder() -> Option<String> {
    let script = "Add-Type -AssemblyName System.Windows.Forms; \
        $d=New-Object System.Windows.Forms.FolderBrowserDialog; \
        if($d.ShowDialog() -eq 'OK'){ [Console]::Out.Write($d.SelectedPath) }";
    let out = Command::new("powershell")
        .args(["-NoProfile", "-STA", "-Command", script])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(win::CREATE_NO_WINDOW)
        .output()
        .ok()?;
    let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if p.is_empty() { None } else { Some(p) }
}

#[tauri::command]
pub fn get_autostart() -> bool {
    crate::autostart::is_enabled()
}

#[tauri::command]
pub fn set_autostart(on: bool) -> Result<bool, String> {
    crate::autostart::set_enabled(on)?;
    Ok(crate::autostart::is_enabled())
}

#[tauri::command]
pub fn list_skins(state: State<AppState>) -> Vec<String> {
    skin::list(&state.config_dir)
}

#[tauri::command]
pub fn get_skin(state: State<AppState>, name: String) -> SkinPayload {
    skin::get(&state.config_dir, &name)
}

#[tauri::command]
pub fn submit_command(app: AppHandle, text: String) {
    crate::runner::submit(&app, text);
}

#[tauri::command]
pub async fn toggle_input(app: AppHandle) {
    let input_open = {
        let st = app.state::<AppState>();
        let p = st.popup.lock().unwrap();
        p.label.is_some() && p.cfg.mode == "input"
    };
    if input_open {
        win::close_popup(&app);
    } else {
        win::open_popup(&app, "input", false);
    }
}

/// Cierra el popup que hace la llamada (si sigue siendo el actual).
#[tauri::command]
pub async fn close_popup(app: AppHandle, window: WebviewWindow) {
    let is_current = {
        let st = app.state::<AppState>();
        let p = st.popup.lock().unwrap();
        p.label.as_deref() == Some(window.label())
    };
    if is_current {
        win::close_popup(&app);
    } else if window.label().starts_with("popup-") {
        let _ = window.destroy();
    }
}

/// El popup la pide al cargar; en ese momento se muestra.
#[tauri::command]
pub async fn popup_config(app: AppHandle, window: WebviewWindow) -> PopupCfg {
    let cfg = {
        let st = app.state::<AppState>();
        let p = st.popup.lock().unwrap();
        p.cfg.clone()
    };
    win::show_popup(&window, cfg.mode == "input");
    cfg
}

#[derive(Serialize)]
pub struct Pos {
    pub x: i32,
    pub y: i32,
}

#[tauri::command]
pub fn sprite_pos(app: AppHandle) -> Pos {
    win::sprite(&app)
        .and_then(|w| w.outer_position().ok())
        .map(|p| Pos { x: p.x, y: p.y })
        .unwrap_or(Pos { x: 0, y: 0 })
}

#[tauri::command]
pub async fn move_sprite(app: AppHandle, x: i32, y: i32) {
    app.state::<AppState>().last_move.store(crate::state::now_ms(), Ordering::SeqCst);
    win::close_popup(&app);
    if let Some(w) = win::sprite(&app) {
        let _ = w.set_position(tauri::PhysicalPosition::new(x, y));
    }
}

#[tauri::command]
pub async fn snap_sprite(app: AppHandle) {
    win::snap_sprite(&app);
}

#[derive(Serialize)]
pub struct Runtime {
    pub skin: String,
    pub visible: bool,
    pub saver: bool,
    pub busy: bool,
}

/// La página del muñeco lo pide al cargar; en ese momento se muestra
/// (si no está oculto), ya con el fondo transparente pintado.
#[tauri::command]
pub async fn runtime_state(app: AppHandle) -> Runtime {
    let st = app.state::<AppState>();
    let visible = st.settings().visible;
    let busy = st.queue.lock().unwrap().running;
    let saver = st.saver.load(Ordering::SeqCst);
    if visible {
        if let Some(w) = win::sprite(&app) {
            win::place_sprite(&app);
            win::show_no_activate(&w);
        }
    }
    Runtime { skin: st.settings().effective_skin(), visible, saver, busy }
}


fn active_profile(state: &AppState) -> Profile {
    state.settings().active()
}

/// Carpetas a las que puede acceder Claude Code con la cuenta activa.
#[tauri::command]
pub fn get_access(state: State<AppState>) -> Result<Vec<String>, String> {
    crate::access::list(&active_profile(&state))
}

#[tauri::command]
pub fn add_access(state: State<AppState>, dir: String) -> Result<Vec<String>, String> {
    crate::access::add(&active_profile(&state), &dir)
}

#[tauri::command]
pub fn remove_access(state: State<AppState>, dir: String) -> Result<Vec<String>, String> {
    crate::access::remove(&active_profile(&state), &dir)
}

/// Asigna una skin a una cuenta ("" = la skin general).
#[tauri::command]
pub async fn set_profile_skin(app: AppHandle, id: String, skin: String) -> Result<Settings, String> {
    let st = app.state::<AppState>();
    let changed = {
        let mut s = st.settings.lock().unwrap();
        let before = s.effective_skin();
        if let Some(p) = s.profiles.iter_mut().find(|p| p.id == id) {
            p.skin = skin;
        }
        s.sanitize();
        before != s.effective_skin()
    };
    st.save();
    if changed {
        win::close_popup(&app);
        win::place_sprite(&app);
        emit_appearance(&app);
    }
    Ok(st.settings())
}

/// Instala una skin eligiendo su carpeta (con skin.json y las hojas PNG).
/// Se copia a la carpeta de skins de Obby. Devuelve la lista de skins.
#[tauri::command]
pub async fn import_skin(app: AppHandle) -> Result<Vec<String>, String> {
    let Some(dir) = pick_folder().await else {
        return Err(String::new()); // cancelado
    };
    let st = app.state::<AppState>();
    skin::import(&st.config_dir, std::path::Path::new(&dir))?;
    Ok(skin::list(&st.config_dir))
}

/// Borra una skin. Las cuentas que la usaban pasan a la skin general y,
/// si era la general, vuelve la de Obby. Devuelve los ajustes actualizados.
#[tauri::command]
pub async fn delete_skin(app: AppHandle, name: String) -> Result<Settings, String> {
    let st = app.state::<AppState>();
    skin::delete(&st.config_dir, &name)?;
    let changed = {
        let mut s = st.settings.lock().unwrap();
        let before = s.effective_skin();
        if s.skin == name {
            s.skin = "default".into();
        }
        for p in s.profiles.iter_mut() {
            if p.skin == name {
                p.skin.clear();
            }
        }
        s.sanitize();
        before != s.effective_skin()
    };
    st.save();
    if changed {
        win::close_popup(&app);
        win::place_sprite(&app);
        emit_appearance(&app);
    }
    Ok(st.settings())
}

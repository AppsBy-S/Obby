//! Carpetas a las que puede acceder Claude Code, por perfil.
//! Edita `permissions` del settings.json de Claude Code del perfil activo
//! (o de %USERPROFILE%\.claude si el perfil no tiene carpeta propia),
//! conservando el resto de ajustes. Solo se tocan:
//!   - permissions.additionalDirectories: las carpetas elegidas
//!   - permissions.allow: se asegura Read, Edit y Write (leer y modificar archivos)
//!
//! No se usa ninguna opción que salte permisos.

use crate::settings::Profile;
use serde_json::{json, Map, Value};
use std::path::PathBuf;

const TOOLS: [&str; 3] = ["Read", "Edit", "Write"];

fn claude_dir(p: &Profile) -> PathBuf {
    if p.config_dir.trim().is_empty() {
        crate::providers::home().join(".claude")
    } else {
        PathBuf::from(p.config_dir.trim())
    }
}

fn file(p: &Profile) -> PathBuf {
    claude_dir(p).join("settings.json")
}

fn read(p: &Profile) -> Result<Map<String, Value>, String> {
    let f = file(p);
    match std::fs::read_to_string(&f) {
        Err(_) => Ok(Map::new()),
        Ok(t) if t.trim().is_empty() => Ok(Map::new()),
        Ok(t) => match serde_json::from_str::<Value>(t.trim_start_matches('\u{feff}')) {
            Ok(Value::Object(m)) => Ok(m),
            _ => Err(format!(
                "El archivo {} no es válido. Corrígelo o bórralo y vuelve a intentarlo.",
                f.display()
            )),
        },
    }
}

fn write(p: &Profile, m: Map<String, Value>) -> Result<(), String> {
    let dir = claude_dir(p);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(&Value::Object(m)).map_err(|e| e.to_string())?;
    let tmp = dir.join("settings.json.obby-tmp");
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, file(p)).map_err(|e| e.to_string())
}

fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(|a| a.as_array())
        .map(|a| a.iter().filter_map(|s| s.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_default()
}

fn same(a: &str, b: &str) -> bool {
    a.trim_end_matches(['\\', '/']).eq_ignore_ascii_case(b.trim_end_matches(['\\', '/']))
}

pub fn list(p: &Profile) -> Result<Vec<String>, String> {
    let m = read(p)?;
    Ok(strings(m.get("permissions").and_then(|x| x.get("additionalDirectories"))))
}

pub fn add(p: &Profile, folder: &str) -> Result<Vec<String>, String> {
    let folder = folder.trim().to_string();
    if folder.is_empty() || !PathBuf::from(&folder).is_dir() {
        return Err("Esa carpeta no existe".into());
    }
    let mut m = read(p)?;
    let perms = m.entry("permissions").or_insert_with(|| json!({}));
    if !perms.is_object() {
        *perms = json!({});
    }
    let po = perms.as_object_mut().unwrap();
    let mut allow = strings(po.get("allow"));
    for t in TOOLS {
        if !allow.iter().any(|a| a == t) {
            allow.push(t.to_string());
        }
    }
    po.insert("allow".into(), json!(allow));
    let mut dirs = strings(po.get("additionalDirectories"));
    if !dirs.iter().any(|d| same(d, &folder)) {
        dirs.push(folder);
    }
    po.insert("additionalDirectories".into(), json!(dirs));
    write(p, m)?;
    list(p)
}

pub fn remove(p: &Profile, folder: &str) -> Result<Vec<String>, String> {
    let mut m = read(p)?;
    if let Some(po) = m.get_mut("permissions").and_then(|x| x.as_object_mut()) {
        let dirs: Vec<String> = strings(po.get("additionalDirectories"))
            .into_iter()
            .filter(|d| !same(d, folder))
            .collect();
        po.insert("additionalDirectories".into(), json!(dirs));
    }
    write(p, m)?;
    list(p)
}

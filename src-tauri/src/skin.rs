//! Skins: la "default" va embebida en el binario; las de usuario se leen de
//! %APPDATA%\com.obby.desktop\skins\<nombre>\ (skin.json + hojas PNG).

use base64::Engine;
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const DEFAULT_JSON: &str = include_str!("../../skins/default/skin.json");
const DEFAULT_SHEETS: [(&str, &[u8]); 4] = [
    ("idle.png", include_bytes!("../../skins/default/idle.png")),
    ("thinking.png", include_bytes!("../../skins/default/thinking.png")),
    ("success.png", include_bytes!("../../skins/default/success.png")),
    ("error.png", include_bytes!("../../skins/default/error.png")),
];
const REQUIRED: [&str; 4] = ["idle", "thinking", "success", "error"];
const MAX_FILE: u64 = 4 * 1024 * 1024;

#[derive(Serialize, Clone)]
pub struct SkinPayload {
    pub manifest: Value,
    /// nombre de hoja -> data URL PNG
    pub sheets: BTreeMap<String, String>,
}

fn data_url(bytes: &[u8]) -> String {
    format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    )
}

fn skins_dir(config_dir: &Path) -> PathBuf {
    config_dir.join("skins")
}

fn default_skin() -> SkinPayload {
    let manifest: Value = serde_json::from_str(DEFAULT_JSON).expect("skin.json por defecto válido");
    let sheets = DEFAULT_SHEETS
        .iter()
        .map(|(n, b)| (n.to_string(), data_url(b)))
        .collect();
    SkinPayload { manifest, sheets }
}

fn read_small(p: &Path) -> Option<Vec<u8>> {
    let md = std::fs::metadata(p).ok()?;
    if !md.is_file() || md.len() > MAX_FILE {
        return None;
    }
    std::fs::read(p).ok()
}

/// Valida y carga una skin de usuario. Cualquier fallo => None.
fn load_user(config_dir: &Path, name: &str) -> Option<SkinPayload> {
    if !crate::settings::valid_skin_name(name) || name == "default" {
        return None;
    }
    load_dir(&skins_dir(config_dir).join(name)).map(|(p, _)| p)
}

/// Valida y carga la skin de una carpeta. Devuelve también los archivos usados.
fn load_dir(dir: &Path) -> Option<(SkinPayload, Vec<String>)> {
    let manifest: Value = serde_json::from_slice(&read_small(&dir.join("skin.json"))?).ok()?;
    let fs = manifest.get("frame_size")?.as_u64()?;
    if !(1..=256).contains(&fs) {
        return None;
    }
    let anims = manifest.get("animations")?.as_object()?;
    let mut sheets = BTreeMap::new();
    for key in REQUIRED {
        let a = anims.get(key)?;
        let frames = a.get("frames")?.as_u64()?;
        let fps = a.get("fps")?.as_f64()?;
        if frames == 0 || frames > 64 || !(fps > 0.0 && fps <= 30.0) {
            return None;
        }
        let sheet = a.get("sheet")?.as_str()?;
        // Solo el nombre de archivo: evita salir de la carpeta de la skin.
        let file = Path::new(sheet).file_name()?.to_str()?.to_string();
        let bytes = read_small(&dir.join(&file))?;
        sheets.insert(file, data_url(&bytes));
    }
    let files = sheets.keys().cloned().collect();
    Some((SkinPayload { manifest, sheets }, files))
}

/// Nombre de skin válido a partir del nombre de la carpeta.
fn name_from(dir: &Path) -> String {
    let raw = dir.file_name().and_then(|n| n.to_str()).unwrap_or("skin");
    let s: String = raw
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '-' })
        .take(64)
        .collect();
    let s = s.trim_matches('-').to_string();
    if s.is_empty() || s == "default" { "skin".into() } else { s }
}

/// Copia una skin válida a la carpeta de skins de Obby.
pub fn import(config_dir: &Path, src: &Path) -> Result<String, String> {
    let (_, files) = load_dir(src).ok_or(
        "Esa carpeta no es una skin válida: necesita skin.json y las cuatro hojas PNG (idle, thinking, success, error).",
    )?;
    let name = name_from(src);
    let dst = skins_dir(config_dir).join(&name);
    std::fs::create_dir_all(&dst).map_err(|e| e.to_string())?;
    std::fs::copy(src.join("skin.json"), dst.join("skin.json")).map_err(|e| e.to_string())?;
    for f in files {
        std::fs::copy(src.join(&f), dst.join(&f)).map_err(|e| e.to_string())?;
    }
    Ok(name)
}

/// Borra una skin instalada (la "default" va dentro del programa y no se borra).
pub fn delete(config_dir: &Path, name: &str) -> Result<(), String> {
    if name == "default" {
        return Err("La skin de Obby viene con el programa y no se puede borrar.".into());
    }
    if !crate::settings::valid_skin_name(name) {
        return Err("Nombre de skin no válido.".into());
    }
    let dir = skins_dir(config_dir).join(name);
    if !dir.is_dir() {
        return Err("Esa skin ya no existe.".into());
    }
    std::fs::remove_dir_all(&dir).map_err(|e| format!("No se pudo borrar la skin: {e}"))
}

pub fn get(config_dir: &Path, name: &str) -> SkinPayload {
    load_user(config_dir, name).unwrap_or_else(default_skin)
}

pub fn frame_size(config_dir: &Path, name: &str) -> u32 {
    get(config_dir, name)
        .manifest
        .get("frame_size")
        .and_then(|v| v.as_u64())
        .unwrap_or(32) as u32
}

pub fn list(config_dir: &Path) -> Vec<String> {
    let mut out = vec!["default".to_string()];
    if let Ok(rd) = std::fs::read_dir(skins_dir(config_dir)) {
        let mut names: Vec<String> = rd
            .flatten()
            .filter(|e| e.path().join("skin.json").is_file())
            .filter_map(|e| e.file_name().to_str().map(|s| s.to_string()))
            .filter(|n| crate::settings::valid_skin_name(n) && n != "default")
            .collect();
        names.sort();
        out.extend(names);
    }
    out
}

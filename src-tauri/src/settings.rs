//! Ajustes persistentes de Obby (settings.json en %APPDATA%\com.obby.desktop\).

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const ANCHORS: [&str; 8] = [
    "top-left",
    "top-center",
    "top-right",
    "middle-left",
    "middle-right",
    "bottom-left",
    "bottom-center",
    "bottom-right",
];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Profile {
    pub id: String,
    pub name: String,
    /// Carpeta para CLAUDE_CONFIG_DIR. Vacía = no se define (usa ~/.claude).
    pub config_dir: String,
    /// Skin del muñeco con esta cuenta. Vacía = la skin general.
    pub skin: String,
}

impl Default for Profile {
    fn default() -> Self {
        Profile {
            id: "default".into(),
            name: "Predeterminado".into(),
            config_dir: String::new(),
            skin: String::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub provider: String,
    pub profiles: Vec<Profile>,
    pub active_profile: String,
    pub workdir: String,
    pub timeout_secs: u64,
    pub anchor: String,
    pub monitor_x: i32,
    pub monitor_y: i32,
    pub scale: u32,
    pub hue: i32,
    pub skin: String,
    pub visible: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            provider: "claude".into(),
            profiles: vec![Profile::default()],
            active_profile: "default".into(),
            workdir: std::env::var("USERPROFILE").unwrap_or_default(),
            timeout_secs: 300,
            anchor: "bottom-right".into(),
            monitor_x: 0,
            monitor_y: 0,
            scale: 4,
            hue: 0,
            skin: "default".into(),
            visible: true,
        }
    }
}

pub fn valid_skin_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

impl Settings {
    pub fn sanitize(&mut self) {
        self.scale = self.scale.clamp(1, 12);
        self.timeout_secs = self.timeout_secs.clamp(10, 3600);
        self.hue = self.hue.clamp(0, 360);
        if !ANCHORS.contains(&self.anchor.as_str()) {
            self.anchor = "bottom-right".into();
        }
        if self.provider != "claude" && self.provider != "codex" {
            self.provider = "claude".into();
        }
        if !valid_skin_name(&self.skin) {
            self.skin = "default".into();
        }
        for p in &mut self.profiles {
            if !p.skin.is_empty() && !valid_skin_name(&p.skin) {
                p.skin.clear();
            }
        }
        if !self.profiles.iter().any(|p| p.id == "default") {
            self.profiles.insert(0, Profile::default());
        }
        if !self.profiles.iter().any(|p| p.id == self.active_profile) {
            self.active_profile = "default".into();
        }
    }

    /// Skin que se ve ahora: la de la cuenta activa (con Claude Code) o la general.
    pub fn effective_skin(&self) -> String {
        if self.provider == "claude" {
            let p = self.active();
            if !p.skin.is_empty() {
                return p.skin;
            }
        }
        self.skin.clone()
    }

    pub fn active(&self) -> Profile {
        self.profiles
            .iter()
            .find(|p| p.id == self.active_profile)
            .cloned()
            .unwrap_or_default()
    }
}

pub fn path(config_dir: &Path) -> PathBuf {
    config_dir.join("settings.json")
}

pub fn load(config_dir: &Path) -> Settings {
    let mut s = std::fs::read_to_string(path(config_dir))
        .ok()
        .and_then(|t| serde_json::from_str::<Settings>(&t).ok())
        .unwrap_or_default();
    s.sanitize();
    s
}

pub fn save(config_dir: &Path, s: &Settings) {
    let _ = std::fs::create_dir_all(config_dir);
    if let Ok(t) = serde_json::to_string_pretty(s) {
        // Escritura atómica sencilla: archivo temporal + renombrado.
        let tmp = config_dir.join("settings.json.tmp");
        if std::fs::write(&tmp, t).is_ok() {
            let _ = std::fs::rename(&tmp, path(config_dir));
        }
    }
}

//! Estado compartido de la aplicación.

use crate::settings::Settings;
use serde::Serialize;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::Mutex;

#[derive(Default)]
pub struct Queue {
    pub items: VecDeque<String>,
    pub running: bool,
}

#[derive(Clone, Debug, Serialize, Default)]
pub struct PopupCfg {
    /// "input" | "bubble"
    pub mode: String,
    /// "left" | "right": lado del muñeco en el que aparece el popup
    pub side: String,
    pub ok: bool,
}

#[derive(Default)]
pub struct Popup {
    pub label: Option<String>,
    pub cfg: PopupCfg,
}

pub struct AppState {
    pub settings: Mutex<Settings>,
    pub config_dir: PathBuf,
    pub queue: Mutex<Queue>,
    pub popup: Mutex<Popup>,
    pub seq: AtomicU64,
    pub saver: AtomicBool,
    /// Momento (ms) del último move_sprite: indica arrastre en curso.
    pub last_move: AtomicU64,
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

impl AppState {
    pub fn new(config_dir: PathBuf, settings: Settings) -> Self {
        AppState {
            settings: Mutex::new(settings),
            config_dir,
            queue: Mutex::new(Queue::default()),
            popup: Mutex::new(Popup::default()),
            seq: AtomicU64::new(0),
            saver: AtomicBool::new(false),
            last_move: AtomicU64::new(0),
        }
    }

    pub fn settings(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }

    pub fn save(&self) {
        let s = self.settings();
        crate::settings::save(&self.config_dir, &s);
    }
}

//! Cola FIFO de órdenes: se ejecutan de una en una en un hilo aparte.

use crate::providers::{self, RunCtx};
use crate::state::AppState;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

pub fn submit(app: &AppHandle, text: String) {
    let text = text.trim().to_string();
    if text.is_empty() {
        return;
    }
    {
        let st = app.state::<AppState>();
        let mut q = st.queue.lock().unwrap();
        q.items.push_back(text);
        if q.running {
            return;
        }
        q.running = true;
    }
    let app = app.clone();
    std::thread::spawn(move || worker(app));
}

fn worker(app: AppHandle) {
    let _ = app.emit("busy", true);
    loop {
        let item = {
            let st = app.state::<AppState>();
            let mut q = st.queue.lock().unwrap();
            match q.items.pop_front() {
                Some(i) => i,
                None => {
                    // Dentro del lock: evita la carrera con un submit simultáneo.
                    q.running = false;
                    let _ = app.emit("busy", false);
                    break;
                }
            }
        };
        let ok = catch_unwind(AssertUnwindSafe(|| run_one(&app, &item))).unwrap_or(false);
        let _ = app.emit("outcome", ok);
        open_bubble(&app, ok);
    }
}

fn run_one(app: &AppHandle, prompt: &str) -> bool {
    let s = app.state::<AppState>().settings();
    let Some(provider) = providers::get(&s.provider) else { return false };
    let workdir = PathBuf::from(&s.workdir);
    if s.workdir.trim().is_empty() || !workdir.is_dir() {
        return false;
    }
    let mut env = Vec::new();
    let profile = s.active();
    if !profile.config_dir.trim().is_empty() {
        env.push(("CLAUDE_CONFIG_DIR".to_string(), profile.config_dir.clone()));
    }
    let folders = crate::access::list(&profile).unwrap_or_default();
    let ctx = RunCtx {
        prompt,
        workdir: &workdir,
        timeout: Duration::from_secs(s.timeout_secs),
        env,
        folders,
    };
    provider.run(&ctx)
}

/// Muestra el bocadillo con el resultado. Si el usuario está escribiendo en
/// el renglón, no se lo cerramos: el resultado se ve solo en la animación.
fn open_bubble(app: &AppHandle, ok: bool) {
    let typing = {
        let st = app.state::<AppState>();
        let p = st.popup.lock().unwrap();
        p.label.is_some() && p.cfg.mode == "input"
    };
    if !typing {
        crate::win::open_popup(app, "bubble", ok);
    }
}

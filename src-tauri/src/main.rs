// Sin consola en release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod access;
mod autostart;
mod commands;
mod providers;
mod runner;
mod settings;
mod skin;
mod state;
mod tray;
mod win;

use state::AppState;
use std::sync::atomic::Ordering;
use std::time::Duration;
use tauri::{Emitter, Manager, RunEvent, WindowEvent};

fn main() {
    if !win::single_instance() {
        return; // ya hay un Obby abierto
    }

    let app = tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle().clone();
            let config_dir = app.path().app_config_dir()?;
            let _ = std::fs::create_dir_all(&config_dir);
            let s = settings::load(&config_dir);
            app.manage(AppState::new(config_dir, s));

            autostart::ensure_registered();
            tray::create(&handle)?;
            win::create_sprite(&handle)?;
            start_power_watch(handle);
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "sprite" {
                if let WindowEvent::ScaleFactorChanged { .. } = event {
                    win::on_scale_changed(window.app_handle());
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::save_settings,
            commands::get_providers,
            commands::add_profile,
            commands::rename_profile,
            commands::delete_profile,
            commands::login_profile,
            commands::profile_status,
            commands::get_access,
            commands::add_access,
            commands::remove_access,
            commands::pick_folder,
            commands::get_autostart,
            commands::set_autostart,
            commands::list_skins,
            commands::get_skin,
            commands::set_profile_skin,
            commands::import_skin,
            commands::delete_skin,
            commands::submit_command,
            commands::toggle_input,
            commands::close_popup,
            commands::popup_config,
            commands::sprite_pos,
            commands::move_sprite,
            commands::snap_sprite,
            commands::runtime_state,
        ])
        .build(tauri::generate_context!())
        .expect("no se pudo iniciar Obby");

    app.run(|_, e| {
        // Cerrar el panel o un popup no termina la app; solo "Salir".
        if let RunEvent::ExitRequested { api, code, .. } = e {
            if code.is_none() {
                api.prevent_exit();
            }
        }
    });
}

/// Sondeo del modo ahorro de energía cada 30 s.
fn start_power_watch(app: tauri::AppHandle) {
    std::thread::spawn(move || {
        let mut first = true;
        loop {
            let on = win::power_saver_on();
            let st = app.state::<AppState>();
            let prev = st.saver.swap(on, Ordering::SeqCst);
            if first || prev != on {
                let _ = app.emit("saver", on);
                first = false;
            }
            std::thread::sleep(Duration::from_secs(30));
        }
    });
}

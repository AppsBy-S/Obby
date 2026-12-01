//! Icono de la bandeja del sistema y su menú.

use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::AppHandle;

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let panel = MenuItemBuilder::with_id("panel", "Panel de control").build(app)?;
    let toggle = MenuItemBuilder::with_id("toggle", "Mostrar u ocultar muñeco").build(app)?;
    let quit = MenuItemBuilder::with_id("quit", "Salir").build(app)?;
    let menu = MenuBuilder::new(app)
        .item(&panel)
        .item(&toggle)
        .separator()
        .item(&quit)
        .build()?;

    let mut b = TrayIconBuilder::with_id("obby")
        .tooltip("Obby")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, ev| {
            let app = app.clone();
            match ev.id().as_ref() {
                // Los manejadores corren en el hilo principal: las ventanas se
                // crean desde otro hilo para evitar bloqueos.
                "panel" => {
                    std::thread::spawn(move || crate::win::open_panel(&app));
                }
                "toggle" => {
                    std::thread::spawn(move || crate::win::toggle_visible(&app));
                }
                "quit" => app.exit(0),
                _ => {}
            }
        })
        .on_tray_icon_event(|tray, ev| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = ev
            {
                let app = tray.app_handle().clone();
                std::thread::spawn(move || crate::win::open_panel(&app));
            }
        });
    if let Some(icon) = app.default_window_icon() {
        b = b.icon(icon.clone());
    }
    b.build(app)?;
    Ok(())
}

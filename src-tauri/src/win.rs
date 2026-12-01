//! Win32 declarado a mano, geometría de anclajes y creación de ventanas
//! (muñeco, popup y panel).

use crate::state::{AppState, PopupCfg};
use std::sync::atomic::Ordering;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

// ---------------------------------------------------------------- FFI Win32

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
struct MonitorInfo {
    cb_size: u32,
    rc_monitor: Rect,
    rc_work: Rect,
    flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Default)]
struct PowerStatus {
    ac: u8,
    battery_flag: u8,
    battery_pct: u8,
    system_status_flag: u8,
    life: u32,
    full_life: u32,
}

#[link(name = "user32")]
extern "system" {
    fn GetWindowLongPtrW(h: isize, idx: i32) -> isize;
    fn SetWindowLongPtrW(h: isize, idx: i32, v: isize) -> isize;
    fn MonitorFromWindow(h: isize, flags: u32) -> isize;
    fn MonitorFromPoint(pt: Point, flags: u32) -> isize;
    fn GetMonitorInfoW(m: isize, info: *mut MonitorInfo) -> i32;
    fn ShowWindow(h: isize, cmd: i32) -> i32;
}

#[repr(C)]
struct Guid {
    d1: u32,
    d2: u16,
    d3: u16,
    d4: [u8; 8],
}

#[link(name = "shell32")]
extern "system" {
    fn SHGetKnownFolderPath(id: *const Guid, flags: u32, token: isize, out: *mut *mut u16) -> i32;
}

#[link(name = "ole32")]
extern "system" {
    fn CoTaskMemFree(p: *mut std::ffi::c_void);
}

#[link(name = "kernel32")]
extern "system" {
    fn GetSystemPowerStatus(s: *mut PowerStatus) -> i32;
    fn CreateMutexW(attrs: *const std::ffi::c_void, owner: i32, name: *const u16) -> isize;
    fn GetLastError() -> u32;
}

const GWL_EXSTYLE: i32 = -20;
const WS_EX_NOACTIVATE: isize = 0x0800_0000;
const WS_EX_TOOLWINDOW: isize = 0x80;
const MONITOR_DEFAULTTOPRIMARY: u32 = 1;
const MONITOR_DEFAULTTONEAREST: u32 = 2;
const SW_HIDE: i32 = 0;
const SW_SHOWNOACTIVATE: i32 = 4;
const ERROR_ALREADY_EXISTS: u32 = 183;
/// Flag de creación de proceso (no de ventana): sin consola.
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn hwnd(w: &WebviewWindow) -> Option<isize> {
    w.hwnd().ok().map(|h| h.0 as isize)
}

fn add_ex_style(h: isize, bits: isize) {
    unsafe {
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
        SetWindowLongPtrW(h, GWL_EXSTYLE, ex | bits);
    }
}

/// Muestra la ventana sin activarla (no roba el foco).
pub fn show_no_activate(w: &WebviewWindow) {
    if let Some(h) = hwnd(w) {
        unsafe {
            ShowWindow(h, SW_SHOWNOACTIVATE);
        }
    }
}

/// Oculta la ventana. Se hace por Win32 (y no con hide()) porque se mostró
/// también por Win32 y tao no conoce ese estado.
pub fn hide_window(w: &WebviewWindow) {
    if let Some(h) = hwnd(w) {
        unsafe {
            ShowWindow(h, SW_HIDE);
        }
    }
}

/// Devuelve (rc_monitor, rc_work) del monitor de un HMONITOR.
fn monitor_rects(m: isize) -> Option<(Rect, Rect)> {
    if m == 0 {
        return None;
    }
    let mut info = MonitorInfo {
        cb_size: std::mem::size_of::<MonitorInfo>() as u32,
        rc_monitor: Rect::default(),
        rc_work: Rect::default(),
        flags: 0,
    };
    let ok = unsafe { GetMonitorInfoW(m, &mut info) };
    if ok == 0 {
        None
    } else {
        Some((info.rc_monitor, info.rc_work))
    }
}

/// Monitor que contiene el punto (o el principal si no hay ninguno).
pub fn rects_at_point(x: i32, y: i32) -> Option<(Rect, Rect)> {
    monitor_rects(unsafe { MonitorFromPoint(Point { x, y }, MONITOR_DEFAULTTOPRIMARY) })
}

/// Monitor en el que está (o más cerca está) la ventana.
pub fn rects_of_window(h: isize) -> Option<(Rect, Rect)> {
    monitor_rects(unsafe { MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST) })
}

fn known_folder(id: Guid) -> Option<String> {
    let mut out: *mut u16 = std::ptr::null_mut();
    let hr = unsafe { SHGetKnownFolderPath(&id, 0, 0, &mut out) };
    if out.is_null() {
        return None;
    }
    let res = if hr == 0 {
        let mut len = 0;
        while unsafe { *out.add(len) } != 0 {
            len += 1;
        }
        let slice = unsafe { std::slice::from_raw_parts(out, len) };
        Some(String::from_utf16_lossy(slice))
    } else {
        None
    };
    unsafe { CoTaskMemFree(out as *mut std::ffi::c_void) };
    res
}

/// Rutas reales (pueden estar en OneDrive) de Escritorio, Documentos y Descargas.
pub fn user_folders() -> Vec<(&'static str, String)> {
    let ids = [
        ("Escritorio", Guid { d1: 0xB4BF_CC3A, d2: 0xDB2C, d3: 0x424C, d4: [0xB0, 0x29, 0x7F, 0xE9, 0x9A, 0x87, 0xC6, 0x41] }),
        ("Documentos", Guid { d1: 0xFDD3_9AD0, d2: 0x238F, d3: 0x46AF, d4: [0xAD, 0xB4, 0x6C, 0x85, 0x48, 0x03, 0x69, 0xC7] }),
        ("Descargas", Guid { d1: 0x374D_E290, d2: 0x123F, d3: 0x4565, d4: [0x91, 0x64, 0x39, 0xC4, 0x92, 0x5E, 0x46, 0x7B] }),
    ];
    ids.into_iter()
        .filter_map(|(n, g)| known_folder(g).map(|p| (n, p)))
        .collect()
}

/// true si Windows está en modo ahorro de energía/batería.
pub fn power_saver_on() -> bool {
    let mut s = PowerStatus::default();
    let ok = unsafe { GetSystemPowerStatus(&mut s) };
    ok != 0 && s.system_status_flag == 1
}

/// Crea el mutex de instancia única. Devuelve false si ya hay otra instancia.
pub fn single_instance() -> bool {
    let name: Vec<u16> = "Local\\Obby-single-instance\0".encode_utf16().collect();
    let h = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
    let err = unsafe { GetLastError() };
    if h == 0 {
        return true; // si no se pudo crear, no bloqueamos el arranque
    }
    // El handle se mantiene abierto mientras viva el proceso.
    err != ERROR_ALREADY_EXISTS
}

// ---------------------------------------------------------------- Anclajes

pub fn anchor_pos(work: Rect, w: i32, h: i32, anchor: &str, m: i32) -> (i32, i32) {
    let (v, hz) = anchor.split_once('-').unwrap_or(("bottom", "right"));
    let x = match hz {
        "left" => work.left + m,
        "center" => work.left + (work.right - work.left - w) / 2,
        _ => work.right - w - m,
    };
    let y = match v {
        "top" => work.top + m,
        "middle" => work.top + (work.bottom - work.top - h) / 2,
        _ => work.bottom - h - m,
    };
    (x, y)
}

pub fn sprite(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window("sprite")
}

/// Tamaño del muñeco en píxeles físicos.
fn sprite_px(app: &AppHandle) -> u32 {
    let st = app.state::<AppState>();
    let s = st.settings();
    let frame = crate::skin::frame_size(&st.config_dir, &s.effective_skin());
    frame * s.scale
}

/// Impone el tamaño físico y coloca el muñeco en su anclaje guardado.
pub fn place_sprite(app: &AppHandle) {
    let Some(w) = sprite(app) else { return };
    let st = app.state::<AppState>();
    let s = st.settings();
    let px = sprite_px(app);
    let _ = w.set_size(PhysicalSize::new(px, px));
    let Some((_, work)) = rects_at_point(s.monitor_x + 1, s.monitor_y + 1) else { return };
    let sf = w.scale_factor().unwrap_or(1.0);
    let m = (12.0 * sf).round() as i32;
    let (x, y) = anchor_pos(work, px as i32, px as i32, &s.anchor, m);
    let _ = w.set_position(PhysicalPosition::new(x, y));
}

/// Al soltar tras arrastrar: anclaje más cercano en el monitor actual.
pub fn snap_sprite(app: &AppHandle) {
    let Some(w) = sprite(app) else { return };
    let Some(h) = hwnd(&w) else { return };
    let Ok(pos) = w.outer_position() else { return };
    let px = sprite_px(app) as i32;
    let Some((mon, work)) = rects_of_window(h) else { return };
    let sf = w.scale_factor().unwrap_or(1.0);
    let m = (12.0 * sf).round() as i32;
    let mut best = ("bottom-right", i64::MAX);
    for a in crate::settings::ANCHORS {
        let (x, y) = anchor_pos(work, px, px, a, m);
        let dx = (x - pos.x) as i64;
        let dy = (y - pos.y) as i64;
        let d = dx * dx + dy * dy;
        if d < best.1 {
            best = (a, d);
        }
    }
    {
        let st = app.state::<AppState>();
        let mut s = st.settings.lock().unwrap();
        s.anchor = best.0.to_string();
        s.monitor_x = mon.left;
        s.monitor_y = mon.top;
    }
    app.state::<AppState>().save();
    place_sprite(app);
}

// ---------------------------------------------------------------- Ventanas

pub fn create_sprite(app: &AppHandle) -> tauri::Result<()> {
    let w = WebviewWindowBuilder::new(app, "sprite", WebviewUrl::App("sprite/index.html".into()))
        .title("Obby")
        .inner_size(128.0, 128.0)
        .visible(false)
        .focused(false)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .shadow(false)
        .build()?;
    if let Some(h) = hwnd(&w) {
        add_ex_style(h, WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW);
    }
    place_sprite(app);
    // Se muestra cuando la página está cargada (runtime_state), para evitar
    // un primer fotograma sin transparencia.
    Ok(())
}

/// Tras un cambio de DPI, tao redimensiona la ventana: volvemos a imponer el
/// tamaño físico desde un hilo corto.
pub fn on_scale_changed(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(60));
        let st = app.state::<AppState>();
        let dragging = crate::state::now_ms().saturating_sub(st.last_move.load(Ordering::SeqCst)) < 1500;
        if dragging {
            // Durante un arrastre solo se corrige el tamaño; al soltar se ancla.
            if let Some(w) = sprite(&app) {
                let px = sprite_px(&app);
                let _ = w.set_size(PhysicalSize::new(px, px));
            }
        } else {
            place_sprite(&app);
        }
    });
}

pub fn close_popup(app: &AppHandle) {
    let label = {
        let st = app.state::<AppState>();
        let mut p = st.popup.lock().unwrap();
        p.label.take()
    };
    if let Some(l) = label {
        if let Some(w) = app.get_webview_window(&l) {
            let _ = w.destroy();
        }
    }
}

/// Abre un popup ("input" o "bubble") junto al muñeco.
pub fn open_popup(app: &AppHandle, mode: &str, ok: bool) {
    let Some(sw) = sprite(app) else { return };
    if !app.state::<AppState>().settings().visible {
        return;
    }
    close_popup(app);
    let Some(sh) = hwnd(&sw) else { return };
    let (Ok(pos), Ok(size)) = (sw.outer_position(), sw.outer_size()) else { return };
    let Some((_, work)) = rects_of_window(sh) else { return };
    let sf = sw.scale_factor().unwrap_or(1.0);
    let (lw, lh) = if mode == "input" { (340.0, 44.0) } else { (260.0, 64.0) };
    let pw = (lw * sf).round() as i32;
    let ph = (lh * sf).round() as i32;
    let gap = (6.0 * sf).round() as i32;
    let (sw_w, sw_h) = (size.width as i32, size.height as i32);
    let right_space = work.right - (pos.x + sw_w);
    let left_space = pos.x - work.left;
    let side = if right_space >= pw + gap {
        "right"
    } else if left_space >= pw + gap {
        "left"
    } else if right_space >= left_space {
        "right"
    } else {
        "left"
    };
    let mut x = if side == "right" { pos.x + sw_w + gap } else { pos.x - gap - pw };
    x = x.clamp(work.left, (work.right - pw).max(work.left));
    let mut y = pos.y + (sw_h - ph) / 2;
    y = y.clamp(work.top, (work.bottom - ph).max(work.top));

    let st = app.state::<AppState>();
    let n = st.seq.fetch_add(1, Ordering::SeqCst);
    let label = format!("popup-{n}");
    {
        let mut p = st.popup.lock().unwrap();
        p.label = Some(label.clone());
        p.cfg = PopupCfg { mode: mode.to_string(), side: side.to_string(), ok };
    }
    let built = WebviewWindowBuilder::new(app, &label, WebviewUrl::App("popup/index.html".into()))
        .title("Obby")
        .inner_size(lw, lh)
        .visible(false)
        .focused(mode == "input")
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .shadow(false)
        .build();
    let Ok(w) = built else {
        st.popup.lock().unwrap().label = None;
        return;
    };
    if let Some(h) = hwnd(&w) {
        let bits = if mode == "input" { WS_EX_TOOLWINDOW } else { WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW };
        add_ex_style(h, bits);
    }
    let _ = w.set_position(PhysicalPosition::new(x, y));
    let _ = w.set_size(PhysicalSize::new(pw as u32, ph as u32));
    // Se muestra cuando la página pide su configuración (popup_config).
}

/// Llamado cuando la página del popup ya cargó: lo muestra.
pub fn show_popup(w: &WebviewWindow, input: bool) {
    if input {
        let _ = w.show();
        let _ = w.set_focus();
    } else {
        show_no_activate(w);
    }
}

pub fn open_panel(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("panel") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let _ = WebviewWindowBuilder::new(app, "panel", WebviewUrl::App("panel/index.html".into()))
        .title("Obby - Panel de control")
        .inner_size(480.0, 700.0)
        .min_inner_size(420.0, 400.0)
        .center()
        .build();
}

/// Alterna mostrar/ocultar el muñeco.
pub fn toggle_visible(app: &AppHandle) {
    let visible = {
        let st = app.state::<AppState>();
        let mut s = st.settings.lock().unwrap();
        s.visible = !s.visible;
        s.visible
    };
    app.state::<AppState>().save();
    set_visible(app, visible);
}

pub fn set_visible(app: &AppHandle, visible: bool) {
    if let Some(w) = sprite(app) {
        if visible {
            place_sprite(app);
            show_no_activate(&w);
        } else {
            close_popup(app);
            hide_window(&w);
        }
    }
    let _ = app.emit("visibility", visible);
}

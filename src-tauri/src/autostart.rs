//! "Iniciar con Windows": clave Run + interruptor de Configuración
//! (Explorer\StartupApproved\Run). Se leen y escriben ambas para que el panel
//! y Configuración > Aplicaciones > Inicio muestren siempre lo mismo.

use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, RegType::REG_BINARY};
use winreg::{RegKey, RegValue};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const NAME: &str = "Obby";

fn exe_value() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    Some(format!("\"{}\"", exe.display()))
}

fn approved_bytes(on: bool) -> Vec<u8> {
    let mut b = vec![0u8; 12];
    b[0] = if on { 0x02 } else { 0x03 };
    b
}

fn write_approved(on: bool) -> std::io::Result<()> {
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(APPROVED)?;
    key.set_raw_value(NAME, &RegValue { bytes: approved_bytes(on), vtype: REG_BINARY })
}

fn ensure_run() -> std::io::Result<()> {
    let Some(val) = exe_value() else { return Ok(()) };
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN)?;
    let current: Option<String> = key.get_value(NAME).ok();
    if current.as_deref() != Some(val.as_str()) {
        key.set_value(NAME, &val)?;
    }
    Ok(())
}

/// Al arrancar: la app siempre aparece en Configuración > Inicio.
/// Si nunca se ha decidido, queda desactivada.
pub fn ensure_registered() {
    let _ = ensure_run();
    let exists = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(APPROVED, KEY_READ)
        .and_then(|k| k.get_raw_value(NAME))
        .is_ok();
    if !exists {
        let _ = write_approved(false);
    }
}

pub fn is_enabled() -> bool {
    let hk = RegKey::predef(HKEY_CURRENT_USER);
    let run_ok = hk
        .open_subkey_with_flags(RUN, KEY_READ)
        .and_then(|k| k.get_value::<String, _>(NAME))
        .is_ok();
    if !run_ok {
        return false;
    }
    match hk
        .open_subkey_with_flags(APPROVED, KEY_READ)
        .and_then(|k| k.get_raw_value(NAME))
    {
        Ok(v) => v.bytes.first().map(|b| b % 2 == 0).unwrap_or(true),
        Err(_) => true,
    }
}

/// Nunca borra Run (si no, desaparecería de la lista de Configuración).
pub fn set_enabled(on: bool) -> Result<(), String> {
    ensure_run().map_err(|e| e.to_string())?;
    write_approved(on).map_err(|e| e.to_string())
}

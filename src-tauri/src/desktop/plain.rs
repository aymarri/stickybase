use super::Told;
use tauri::{AppHandle, WebviewWindow};

pub fn start(_app: &AppHandle, _told: Told) {}

pub fn person_is_moving() -> bool {
    true
}

pub fn screen_id(name: &str) -> String {
    name.into()
}

pub fn attach(_window: &WebviewWindow) -> tauri::Result<()> {
    Ok(())
}

pub fn set_locked(window: &WebviewWindow, locked: bool) -> tauri::Result<()> {
    window.set_resizable(!locked)
}

pub fn show(window: &WebviewWindow, _focus: bool) -> tauri::Result<()> {
    window.show()
}

pub fn hide(window: &WebviewWindow) -> tauri::Result<()> {
    window.hide()
}

pub fn uncover(_note: &WebviewWindow, _checks: u32) -> bool {
    true
}

pub fn take_keyboard(note: &WebviewWindow) -> bool {
    let _ = show(note, true);
    true
}

pub fn letter_of(_keys: &str) -> Option<String> {
    None
}

pub fn report() -> String {
    "Stickybase does not support this system.".into()
}

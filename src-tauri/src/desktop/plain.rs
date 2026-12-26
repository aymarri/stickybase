use tauri::{AppHandle, WebviewWindow};

pub fn start(_app: &AppHandle, _screens_changed: fn(&AppHandle)) {}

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

pub fn report() -> String {
    "Stickybase does not support this system.".into()
}

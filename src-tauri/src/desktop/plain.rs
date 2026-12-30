use super::Told;
use crate::notes::{LABEL_SIZE, MIN_HEIGHT, MIN_WIDTH};
use tauri::{window::Color, AppHandle, WebviewWindow};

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

pub fn set_label(window: &WebviewWindow, is_label: bool) -> tauri::Result<()> {
    let (width, height) = if is_label {
        LABEL_SIZE
    } else {
        (MIN_WIDTH, MIN_HEIGHT)
    };
    window.set_min_size(Some(tauri::LogicalSize::new(width, height)))
}

pub fn set_locked(window: &WebviewWindow, locked: bool) -> tauri::Result<()> {
    window.set_resizable(!locked)
}

pub fn set_see_through(_: &WebviewWindow, _on: bool, _paper: Color) -> tauri::Result<()> {
    Ok(())
}

/// Someone started to drag a label, at a place in it that only Windows needs to know.
pub fn drag_label(window: &WebviewWindow, _held: (f64, f64)) -> tauri::Result<()> {
    window.start_dragging()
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

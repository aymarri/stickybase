//! What the Settings page shows and changes.

use crate::{
    notes::NewNotes,
    phone,
    shortcut::{self, FindKeys},
    startup,
    state::App,
    storage::Copy,
    tray, windows,
};
use serde::Serialize;
use std::{thread, time::Duration};
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    start_at_login: bool,
    new_notes: NewNotes,
    find_keys: FindKeys,
    copies: Vec<Copy>,
    /// How many deleted notes are kept.
    deleted: usize,
    phone: phone::View,
}

#[tauri::command]
pub fn load_settings(handle: AppHandle, app: State<'_, App>) -> Settings {
    let copies = app.copies();
    let find_keys = shortcut::now(&handle);
    let phone = phone::view(&handle);
    let inner = app.lock();
    Settings {
        start_at_login: startup::is_on(),
        new_notes: inner.board.new_notes.clone(),
        find_keys,
        copies,
        deleted: inner.board.deleted.len(),
        phone,
    }
}

/// Gives what is really set, which can differ when the system refuses.
#[tauri::command]
pub fn set_start_at_login(app: AppHandle, on: bool) -> bool {
    startup::set(on);
    tray::refresh(&app);
    startup::is_on()
}

#[tauri::command]
pub fn set_new_notes(app: State<'_, App>, new_notes: NewNotes) {
    app.change(|board| board.new_notes = new_notes.cleaned());
}

/// Replaces all notes by those in a copy.
// Opens windows, so it must be async.
#[tauri::command]
pub async fn use_copy(app: AppHandle, name: String) -> Result<(), String> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        collect_typing(&handle);
        handle.state::<App>().use_copy(&name)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())?;
    windows::show_all(&app);
    tray::refresh(&app);
    windows::reload_all(&app).map_err(|e| e.to_string())
}

/// Removes deleted notes and old copies for good.
#[tauri::command]
pub async fn forget_deleted(app: AppHandle) -> Result<(), String> {
    let handle = app.clone();
    let done = tauri::async_runtime::spawn_blocking(move || {
        collect_typing(&handle);
        handle.state::<App>().forget_deleted()
    })
    .await
    .map_err(|e| e.to_string())?;
    tray::refresh(&app);
    // A note that was just deleted may still be offering to undo that.
    windows::close_deleted(&app);
    done.map_err(|e| e.to_string())
}

/// A note keeps the newest typing to itself for a moment. This asks for it.
pub fn collect_typing(app: &AppHandle) {
    let _ = app.emit("flush", ());
    thread::sleep(Duration::from_millis(500));
}

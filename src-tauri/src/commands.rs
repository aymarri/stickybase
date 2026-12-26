//! The only functions a note window can call. Each one acts on the window's own note.

use crate::{
    desktop,
    notes::Content,
    state::App,
    windows::{self, id_of},
};
use serde::Serialize;
use tauri::{AppHandle, State, WebviewWindow};

#[derive(Serialize)]
pub struct NoteView {
    content: Content,
    notice: Option<&'static str>,
    blocked: bool,
}

#[tauri::command]
pub fn load_note(window: WebviewWindow, app: State<'_, App>) -> Option<NoteView> {
    let mut inner = app.lock();
    if inner.blocked {
        return Some(NoteView {
            content: Content::default(),
            notice: inner.notice,
            blocked: true,
        });
    }
    let content = inner.board.note(id_of(window.label())?)?.content.clone();
    // Shown once, on whichever note asks first.
    let notice = inner.notice.take();
    Some(NoteView {
        content,
        notice,
        blocked: false,
    })
}

#[tauri::command]
pub fn save_note(window: WebviewWindow, app: State<'_, App>, content: Content) {
    let Some(id) = id_of(window.label()) else {
        return;
    };
    let was_locked = app.note(id).map(|n| n.content.locked);
    let locked = content.locked;
    if app.change(|board| board.set_content(id, content)) && was_locked != Some(locked) {
        let _ = desktop::set_locked(&window, locked);
    }
}

// Creating a window from a command that is not async freezes on Windows.
#[tauri::command]
pub async fn new_note(app: AppHandle, window: WebviewWindow) -> Result<(), String> {
    windows::new_note(&app, id_of(window.label())).map_err(|e| e.to_string())
}

/// Removes the note but leaves its window open, so that it can offer to undo.
#[tauri::command]
pub fn delete_note(window: WebviewWindow, app: State<'_, App>) -> bool {
    id_of(window.label()).is_some_and(|id| app.change(|board| board.delete(id)))
}

#[tauri::command]
pub fn undo_delete(window: WebviewWindow, app: State<'_, App>) -> bool {
    id_of(window.label())
        .is_some_and(|id| app.change(|board| board.undo_delete(Some(id))).is_some())
}

/// Closes the window of a deleted note. Does nothing if the note is back.
#[tauri::command]
pub fn close_note(window: WebviewWindow, app: State<'_, App>) {
    if id_of(window.label()).is_some_and(|id| app.note(id).is_none()) {
        let _ = window.destroy();
    }
}

#[tauri::command]
pub async fn list_fonts() -> Vec<String> {
    tauri::async_runtime::spawn_blocking(|| {
        let mut fonts = fontdb::Database::new();
        fonts.load_system_fonts();
        let mut names: Vec<String> = fonts
            .faces()
            .filter_map(|face| face.families.first())
            .map(|(name, _)| name.clone())
            // Names like ".SF NS" are private to the system.
            .filter(|name| !name.starts_with(['.', '@']))
            .collect();
        names.sort_by_key(|name| name.to_lowercase());
        names.dedup();
        names
    })
    .await
    .unwrap_or_default()
}

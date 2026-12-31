//! The only functions a note window can call. Each one acts on the window's own note.

use crate::{
    clock, desktop, find, info,
    notes::{Content, Note, Style},
    shortcut,
    state::App,
    tray,
    windows::{self, id_of},
};
use serde::Serialize;
use tauri::{AppHandle, Manager, State, Url, WebviewWindow};

#[derive(Serialize)]
pub struct NoteView {
    content: Content,
    notice: Option<String>,
    blocked: bool,
    shrunk: bool,
    /// The keys for "Find or add", on the very first note only.
    tip: Option<String>,
    /// To send back with every save.
    generation: u64,
}

#[tauri::command]
pub fn load_note(window: WebviewWindow, app: State<'_, App>) -> Option<NoteView> {
    let keys = shortcut::working(window.app_handle());
    let mut inner = app.lock();
    if inner.blocked {
        return Some(NoteView {
            content: Content::default(),
            notice: inner.notice.clone(),
            blocked: true,
            shrunk: false,
            tip: None,
            generation: 0,
        });
    }
    let id = id_of(window.label())?;
    let tip = keys.filter(|_| inner.take_tip(id));
    let note = inner.board.note(id)?;
    let (content, shrunk) = (note.content.clone(), note.is_shrunk());
    // Shown once, on whichever note asks first. A label has no room for it, so it leaves that to
    // an open note. If there is none, the page opens the note.
    let for_another = shrunk && !inner.board.notes.iter().all(Note::is_shrunk);
    let notice = inner.notice.take_if(|_| !for_another);
    Some(NoteView {
        content,
        notice,
        blocked: false,
        shrunk,
        tip,
        generation: inner.generation,
    })
}

/// `settled` has the numbers of what a phone asked for and what is now part of the note. They are
/// saved together with it, so that a restart can't come in between and do it again.
#[tauri::command]
pub fn save_note(
    window: WebviewWindow,
    app: State<'_, App>,
    content: Content,
    generation: u64,
    settled: Vec<String>,
) {
    let Some(id) = id_of(window.label()) else {
        return;
    };
    if generation != app.lock().generation {
        return;
    }
    let was_locked = app.note(id).map(|n| n.content.locked);
    let locked = content.locked;
    let saved = app.change(|board| {
        board.settle(settled);
        board.set_content(id, content)
    });
    if saved && was_locked != Some(locked) {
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
    let now = clock::now().seconds;
    let deleted = id_of(window.label()).is_some_and(|id| app.change(|board| board.delete(id, now)));
    tray::refresh(window.app_handle());
    deleted
}

#[tauri::command]
pub fn undo_delete(window: WebviewWindow, app: State<'_, App>) -> bool {
    let restored = id_of(window.label())
        .is_some_and(|id| app.change(|board| board.undo_delete(Some(id))).is_some());
    tray::refresh(window.app_handle());
    restored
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

/// Moves or resizes the note by a few pixels, for people who do not use a mouse.
#[tauri::command]
pub fn nudge(window: WebviewWindow, app: State<'_, App>, x: i32, y: i32, wider: i32, taller: i32) {
    let note = id_of(window.label()).and_then(|id| app.note(id));
    if note.is_some_and(|n| !n.content.locked) {
        windows::nudge(&window, (x, y), (wider, taller));
    }
}

/// Makes the note a small label, or opens it again. The page has already changed.
#[tauri::command]
pub fn shrink_note(window: WebviewWindow, shrunk: bool) {
    windows::set_shrunk(&window, shrunk);
}

/// A label is being dragged, from this place in it.
#[tauri::command]
pub fn drag_label(window: WebviewWindow, x: f64, y: f64) -> Result<(), String> {
    desktop::drag_label(&window, (x, y)).map_err(|e| e.to_string())
}

/// Someone is moving the slider for this. The look itself is saved with the note, as always.
#[tauri::command]
pub fn see_through(window: WebviewWindow, style: Style) {
    windows::see_through(&window, &style);
}

/// Moves the keyboard to the next note. Notes are not in Alt+Tab.
#[tauri::command]
pub fn next_note(app: AppHandle, window: WebviewWindow) {
    windows::focus_after(&app, id_of(window.label()));
}

#[tauri::command]
pub async fn open_help(app: AppHandle) -> Result<(), String> {
    info::open(&app, "help").map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn open_settings(app: AppHandle) -> Result<(), String> {
    info::open(&app, "settings").map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn open_find(app: AppHandle) -> Result<(), String> {
    find::open(&app, "find").map_err(|e| e.to_string())
}

/// Opens a web address that is written in a note, in the browser.
#[tauri::command]
pub fn open_link(window: WebviewWindow, address: &str) -> Result<(), String> {
    if id_of(window.label()).is_none() {
        return Err("Only a note can do this".into());
    }
    let link = web_address(address).ok_or("Not a web address")?;
    info::open_in_browser(link.as_str())
}

/// Only addresses of web pages, so never a file or another program. A name before an @ can
/// make an address look like a different site, so those are refused too.
fn web_address(address: &str) -> Option<Url> {
    let url = Url::parse(address).ok()?;
    let is_web = matches!(url.scheme(), "http" | "https") && url.has_host();
    (is_web && url.username().is_empty() && url.password().is_none()).then_some(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_web_addresses_can_be_opened() {
        for good in [
            "https://example.com/a?b=c#d",
            "http://localhost:3000",
            "https://xn--mnchen-3ya.de/",
        ] {
            assert!(web_address(good).is_some(), "{good}");
        }
        for bad in [
            "",
            "example.com",
            "file:///C:/Windows/System32/calc.exe",
            "C:\\Windows\\System32\\calc.exe",
            "\\\\server\\share",
            "javascript:alert(1)",
            "ms-settings:about",
            "mailto:someone@example.com",
            "https://",
            "https://bank.example@evil.example/",
            "https://user:pass@example.com/",
        ] {
            assert!(web_address(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn lookalike_letters_are_shown_as_what_they_are() {
        // The first letter is Cyrillic.
        let url = web_address("https://\u{430}pple.com/").unwrap();
        assert_eq!(url.as_str(), "https://xn--pple-43d.com/");
    }
}

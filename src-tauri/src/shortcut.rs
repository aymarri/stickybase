//! The keys that open "Find or add" while another app is in use.

use crate::{desktop, find, state::App};
use serde::Serialize;
use std::sync::{Mutex, PoisonError};
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

/// Why the chosen keys do not work, if they don't.
#[derive(Default)]
pub struct Problem(Mutex<Option<String>>);

impl Problem {
    fn set(&self, problem: Option<String>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = problem;
    }
}

#[derive(Serialize)]
pub struct FindKeys {
    /// Like "Control+Alt+KeyN". None when they are turned off.
    keys: Option<String>,
    problem: Option<String>,
}

pub fn now(app: &AppHandle) -> FindKeys {
    let problem = app.state::<Problem>();
    let problem = problem.0.lock().unwrap_or_else(PoisonError::into_inner);
    FindKeys {
        keys: app.state::<App>().lock().board.find_keys.clone(),
        problem: problem.clone(),
    }
}

/// The keys, if they open "Find or add" now.
pub fn working(app: &AppHandle) -> Option<String> {
    let now = now(app);
    now.keys.filter(|_| now.problem.is_none())
}

/// Starts listening to the saved keys.
pub fn set_up(app: &AppHandle) {
    let keys = app.state::<App>().lock().board.find_keys.clone();
    let problem = keys.and_then(|keys| listen(app, &keys).err());
    app.state::<Problem>().set(problem);
}

/// Changes the keys, or turns them off. When the new ones can't be used, the old ones stay.
#[tauri::command]
pub async fn set_find_keys(app: AppHandle, keys: Option<String>) -> Result<(), String> {
    let state = app.state::<App>();
    let old = state.lock().board.find_keys.clone();
    let shortcuts = app.global_shortcut();
    let is_used = |keys: &String| shortcuts.is_registered(keys.as_str());
    if let Some(keys) = keys.as_ref().filter(|keys| !is_used(keys)) {
        listen(&app, keys)?;
    }
    if let Some(old) = old.filter(|old| Some(old) != keys.as_ref() && is_used(old)) {
        let _ = shortcuts.unregister(old.as_str());
    }
    state.change(|board| board.find_keys = keys);
    app.state::<Problem>().set(None);
    Ok(())
}

fn listen(app: &AppHandle, keys: &str) -> Result<(), String> {
    if let Some(letter) = desktop::letter_of(keys) {
        return Err(format!(
            "On one of your keyboards these keys type \u{201c}{letter}\u{201d}, so they would get in the way."
        ));
    }
    let open = |app: &AppHandle, _: &_, event: tauri_plugin_global_shortcut::ShortcutEvent| {
        if event.state == ShortcutState::Pressed {
            let app = app.clone();
            // Creating a window inside this handler would freeze on Windows.
            tauri::async_runtime::spawn(async move {
                let _ = find::open(&app, "add");
            });
        }
    };
    app.global_shortcut()
        .on_shortcut(keys, open)
        .map_err(|_| "Another app or your computer already uses these keys.".into())
}

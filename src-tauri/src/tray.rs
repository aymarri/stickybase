//! The tray icon on Windows and the menu bar icon on macOS.

use crate::{desktop, state::App, windows};
use std::sync::Mutex;
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    AppHandle, Manager, Wry,
};
use tauri_plugin_autostart::ManagerExt;

struct Items(Mutex<(MenuItem<Wry>, CheckMenuItem<Wry>)>);

/// Turns on start at login the first time the app runs. After that it is the user's choice.
pub fn set_up_startup(app: &AppHandle) {
    // A development build would register its own temporary path.
    if cfg!(debug_assertions) {
        return;
    }
    let state = app.state::<App>();
    let (blocked, configured) = {
        let inner = state.lock();
        (inner.blocked, inner.board.startup_configured)
    };
    if blocked {
        return;
    }
    let startup = app.autolaunch();
    if !configured {
        if startup.enable().is_ok() {
            state.change(|board| board.startup_configured = true);
        }
    } else if startup.is_enabled().unwrap_or(false) {
        // Updates the saved path in case the app was moved.
        let _ = startup.enable();
    }
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let item = |id, text| MenuItem::with_id(app, id, text, true, None::<&str>);
    let toggle = item("toggle", "Hide notes")?;
    let startup = CheckMenuItem::with_id(
        app,
        "startup",
        "Start at login",
        true,
        app.autolaunch().is_enabled().unwrap_or(false),
        None::<&str>,
    )?;
    let line = || PredefinedMenuItem::separator(app);
    let menu = Menu::with_items(
        app,
        &[
            &item("new", "New note")?,
            &toggle,
            &item("undo", "Bring back deleted note")?,
            &line()?,
            &startup,
            &item("report", "Save a desktop report")?,
            &line()?,
            &item("quit", "Quit Stickybase")?,
        ],
    )?;
    app.manage(Items(Mutex::new((toggle, startup))));

    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip("Stickybase")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| on_click(app, event.id().as_ref()));
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

fn on_click(app: &AppHandle, id: &str) {
    match id {
        "new" | "undo" => {
            let (app, new) = (app.clone(), id == "new");
            // Creating a window inside this handler would freeze on Windows.
            tauri::async_runtime::spawn(async move {
                let _ = if new {
                    windows::new_note(&app, None)
                } else {
                    windows::undo_delete(&app)
                };
            });
        }
        "toggle" => windows::toggle_hidden(app),
        "startup" => {
            let startup = app.autolaunch();
            let _ = if startup.is_enabled().unwrap_or(false) {
                startup.disable()
            } else {
                startup.enable()
            };
            refresh(app);
        }
        "report" => save_report(app),
        "quit" => app.exit(0),
        _ => {}
    }
}

/// Makes the menu match what is really set.
pub fn refresh(app: &AppHandle) {
    let hidden = app.state::<App>().lock().hidden;
    let Some(items) = app.try_state::<Items>() else {
        return;
    };
    if let Ok(items) = items.0.lock() {
        let text = if hidden { "Show notes" } else { "Hide notes" };
        let _ = items.0.set_text(text);
        let _ = items
            .1
            .set_checked(app.autolaunch().is_enabled().unwrap_or(false));
    };
}

/// Writes a text file that helps to explain why a note is in the wrong place, and shows it.
fn save_report(app: &AppHandle) {
    let state = app.state::<App>();
    let path = state.folder().join("desktop-report.txt");
    let text = format!(
        "Stickybase {}\n\n{}",
        app.package_info().version,
        desktop::report()
    );
    let saved = std::fs::create_dir_all(state.folder()).and_then(|()| std::fs::write(&path, text));
    #[cfg(windows)]
    let _ = saved.and_then(|()| std::process::Command::new("notepad.exe").arg(&path).spawn());
    #[cfg(not(windows))]
    let _ = saved.and_then(|()| {
        std::process::Command::new("open")
            .arg("-t")
            .arg(&path)
            .spawn()
    });
}

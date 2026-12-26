//! The tray icon on Windows and the menu bar icon on macOS.

use crate::{desktop, startup, state::App, windows};
use std::sync::Mutex;
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    AppHandle, Manager, Wry,
};

struct Items(Mutex<(MenuItem<Wry>, CheckMenuItem<Wry>)>);

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let item = |id, text| MenuItem::with_id(app, id, text, true, None::<&str>);
    let toggle = item("toggle", "Hide notes")?;
    let at_login = CheckMenuItem::with_id(
        app,
        "startup",
        "Start at login",
        true,
        startup::is_on(),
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
            &at_login,
            &item("report", "Save a desktop report")?,
            &line()?,
            &item("quit", "Quit Stickybase")?,
        ],
    )?;
    app.manage(Items(Mutex::new((toggle, at_login))));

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
            startup::set(!startup::is_on());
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
        let _ = items.1.set_checked(startup::is_on());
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

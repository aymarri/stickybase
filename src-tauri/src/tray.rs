//! The tray icon on Windows and the menu bar icon on macOS.

use crate::{find, info, notes::Note, startup, state::App, windows};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    AppHandle, Manager, Runtime, Wry,
};

const ID: &str = "main";

struct Items {
    toggle: MenuItem<Wry>,
    line_up: MenuItem<Wry>,
    undo: MenuItem<Wry>,
    at_login: CheckMenuItem<Wry>,
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let item = |id, text| MenuItem::with_id(app, id, text, true, None::<&str>);
    let toggle = item("toggle", "Hide notes")?;
    let line_up = item("line-up", "Line up labels")?;
    let undo = item("undo", "Bring back deleted note")?;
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
            &item("find", "Find or add")?,
            &toggle,
            &line_up,
            &undo,
            &line()?,
            &at_login,
            &item("settings", "Settings")?,
            &line()?,
            &item("help", "Help")?,
            &item("about", "About Stickybase")?,
            &item("update", "Check for updates")?,
            &line()?,
            &item("quit", "Quit Stickybase")?,
        ],
    )?;
    app.manage(Items {
        toggle,
        line_up,
        undo,
        at_login,
    });
    refresh(app);

    let mut tray = TrayIconBuilder::with_id(ID)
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
        "find" => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                let _ = find::open(&app, "find");
            });
        }
        "toggle" => windows::toggle_hidden(app),
        "line-up" => windows::line_up(app),
        "startup" => {
            startup::set(!startup::is_on());
            refresh(app);
        }
        "settings" | "help" | "about" | "update" => {
            let (app, page) = (app.clone(), id.to_owned());
            tauri::async_runtime::spawn(async move {
                let _ = info::open(&app, &page);
            });
        }
        "quit" => app.exit(0),
        _ => {}
    }
}

pub fn set_visible<R: Runtime>(app: &AppHandle<R>, visible: bool) {
    if let Some(tray) = app.tray_by_id(ID) {
        let _ = tray.set_visible(visible);
    }
}

/// Makes the menu match what is really set.
pub fn refresh(app: &AppHandle) {
    let (hidden, can_undo, has_labels) = {
        let state = app.state::<App>();
        let inner = state.lock();
        let board = &inner.board;
        (
            inner.hidden,
            !board.deleted.is_empty(),
            board.notes.iter().any(Note::is_shrunk),
        )
    };
    let Some(items) = app.try_state::<Items>() else {
        return;
    };
    let text = if hidden { "Show notes" } else { "Hide notes" };
    let _ = items.toggle.set_text(text);
    let _ = items.line_up.set_enabled(has_labels);
    let _ = items.undo.set_enabled(can_undo);
    let _ = items.at_login.set_checked(startup::is_on());
}

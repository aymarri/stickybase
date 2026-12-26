//! One window for each note: opening, placing, showing and hiding.

use crate::{
    desktop,
    notes::{Frame, Note, MIN_HEIGHT, MIN_WIDTH},
    placement::{place, Screen},
    state::App,
};
use tauri::{
    window::Color, AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder, Window, WindowEvent,
};

pub fn id_of(label: &str) -> Option<u64> {
    label.strip_prefix("note-")?.parse().ok()
}

fn label(id: u64) -> String {
    format!("note-{id}")
}

pub fn open_all(app: &AppHandle) -> tauri::Result<()> {
    let state = app.state::<App>();
    let (blocked, first_run, mut notes) = {
        let inner = state.lock();
        (inner.blocked, inner.first_run, inner.board.notes.clone())
    };
    if blocked {
        // A window with only a message. Note 0 is never saved.
        let mut board = crate::notes::Board::default();
        let mut note = board.add(None);
        note.id = 0;
        return open(app, &note, false);
    }
    if notes.is_empty() && (first_run || state.lock().notice.is_some()) {
        notes.push(state.change(|board| board.add(None)));
    }
    for note in &notes {
        open(app, note, first_run)?;
    }
    Ok(())
}

pub fn new_note(app: &AppHandle, like: Option<u64>) -> tauri::Result<()> {
    let state = app.state::<App>();
    if state.lock().blocked {
        return Ok(());
    }
    let note = state.change(|board| board.add(like));
    show_all(app);
    open(app, &note, true)
}

pub fn undo_delete(app: &AppHandle) -> tauri::Result<()> {
    let restored = app.state::<App>().change(|board| board.undo_delete(None));
    let Some(note) = restored else {
        return Ok(());
    };
    show_all(app);
    crate::tray::refresh(app);
    // The window may still be open, offering the same undo.
    if app.get_webview_window(&label(note.id)).is_some() {
        return app.emit_to(label(note.id), "restored", ());
    }
    open(app, &note, false)
}

fn open(app: &AppHandle, note: &Note, focus: bool) -> tauri::Result<()> {
    let window = WebviewWindowBuilder::new(app, label(note.id), WebviewUrl::default())
        .title("Stickybase")
        .inner_size(note.frame.width, note.frame.height)
        .min_inner_size(MIN_WIDTH, MIN_HEIGHT)
        .background_color(colour(&note.content.style.background))
        .decorations(false)
        .maximizable(false)
        .minimizable(false)
        .skip_taskbar(true)
        // On macOS, one click ticks a box instead of only selecting the window.
        .accept_first_mouse(true)
        .focused(false)
        .visible(false)
        .build()?;

    let app = app.clone();
    let (id, frame, locked) = (note.id, note.frame, note.content.locked);
    window.clone().run_on_main_thread(move || {
        let state = app.state::<App>();
        let others: Vec<_> = {
            let inner = state.lock();
            let notes = inner.board.notes.iter().filter(|n| n.id != id);
            notes.filter_map(|n| n.frame.position).collect()
        };
        let at = place(
            frame.position,
            (frame.width, frame.height),
            &screens(&app),
            &others,
        );
        move_to(&window, at, (frame.width, frame.height));
        let _ = desktop::attach(&window);
        let _ = desktop::set_locked(&window, locked);
        let hidden = {
            let mut inner = state.lock();
            inner.placed.insert(id);
            inner.hidden
        };
        remember_frame(&app, id, &window);
        if !hidden {
            let _ = desktop::show(&window, focus);
        }
    })
}

pub fn show_all(app: &AppHandle) {
    set_hidden(app, false);
}

/// The open note windows, oldest note first.
fn notes(app: &AppHandle) -> Vec<(u64, WebviewWindow)> {
    let windows = app.webview_windows().into_iter();
    let mut notes: Vec<_> = windows
        .filter_map(|(label, window)| Some((id_of(&label)?, window)))
        .collect();
    notes.sort_by_key(|(id, _)| *id);
    notes
}

pub fn show_and_focus(app: &AppHandle) {
    show_all(app);
    let app = app.clone();
    let _ = app
        .clone()
        .run_on_main_thread(move || focus_after(&app, None));
}

/// Gives the keyboard to the note after this one, or to the first.
pub fn focus_after(app: &AppHandle, id: Option<u64>) {
    let notes = notes(app);
    let next = notes.iter().find(|(n, _)| Some(*n) > id).or(notes.first());
    if let Some((_, window)) = next {
        let _ = desktop::show(window, true);
    }
}

/// Moves and grows a note, in logical pixels.
pub fn nudge(window: &WebviewWindow, by: (i32, i32), grow: (i32, i32)) {
    let (Ok(at), Ok(scale), Some(size)) = (
        window.outer_position(),
        window.scale_factor(),
        logical_size(window),
    ) else {
        return;
    };
    let px = |v: i32| (f64::from(v) * scale).round() as i32;
    if by != (0, 0) {
        let to = (at.x + px(by.0), at.y + px(by.1));
        // Never let a note be pushed off every screen.
        if place(Some(to), size, &screens(window.app_handle()), &[]) == to {
            move_to(window, to, size);
        }
    }
    if grow != (0, 0) {
        let width = (size.0 + f64::from(grow.0)).max(MIN_WIDTH);
        let height = (size.1 + f64::from(grow.1)).max(MIN_HEIGHT);
        let _ = window.set_size(LogicalSize::new(width, height));
    }
}

pub fn toggle_hidden(app: &AppHandle) {
    let hidden = app.state::<App>().lock().hidden;
    set_hidden(app, !hidden);
}

fn set_hidden(app: &AppHandle, hidden: bool) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        {
            let state = handle.state::<App>();
            let mut inner = state.lock();
            if inner.hidden == hidden {
                return;
            }
            inner.hidden = hidden;
        }
        for (_, window) in notes(&handle) {
            let _ = if hidden {
                desktop::hide(&window)
            } else {
                desktop::show(&window, false)
            };
        }
        crate::tray::refresh(&handle);
    });
}

/// The size comes after the position, because the screen decides the scale.
fn move_to(window: &WebviewWindow, at: (i32, i32), size: (f64, f64)) {
    let _ = window.set_position(PhysicalPosition::new(at.0, at.1));
    let _ = window.set_size(LogicalSize::new(size.0, size.1));
}

/// Moves notes that ended up on a screen that is no longer there.
pub fn bring_back_unreachable(app: &AppHandle) {
    let screens = screens(app);
    if screens.is_empty() {
        return;
    }
    let mut taken = Vec::new();
    for (_, window) in notes(app) {
        let (Some(at), Some(size)) = (window.outer_position().ok(), logical_size(&window)) else {
            continue;
        };
        let to = place(Some((at.x, at.y)), size, &screens, &taken);
        if to != (at.x, at.y) {
            move_to(&window, to, size);
        }
        taken.push(to);
    }
}

pub fn on_event(window: &Window, event: &WindowEvent) {
    match event {
        // Alt+F4 must not lose a note. Notes are deleted with their own button.
        WindowEvent::CloseRequested { api, .. } if id_of(window.label()).is_some() => {
            api.prevent_close();
        }
        WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
            let app = window.app_handle();
            if let (Some(id), Some(w)) = (
                id_of(window.label()),
                app.get_webview_window(window.label()),
            ) {
                remember_frame(app, id, &w);
            }
        }
        WindowEvent::Destroyed => {
            if let Some(id) = id_of(window.label()) {
                window.state::<App>().lock().placed.remove(&id);
            }
        }
        _ => {}
    }
}

fn remember_frame(app: &AppHandle, id: u64, window: &WebviewWindow) {
    let (Ok(at), Some((width, height))) = (window.outer_position(), logical_size(window)) else {
        return;
    };
    let frame = Frame {
        position: Some((at.x, at.y)),
        width,
        height,
    };
    let state = app.state::<App>();
    {
        let inner = state.lock();
        let same = inner.board.note(id).is_none_or(|n| n.frame == frame);
        if same || !inner.placed.contains(&id) {
            return;
        }
    }
    state.change(|board| board.set_frame(id, frame));
}

fn logical_size(window: &WebviewWindow) -> Option<(f64, f64)> {
    let size = window
        .inner_size()
        .ok()?
        .to_logical::<f64>(window.scale_factor().ok()?);
    Some((size.width.round(), size.height.round()))
}

/// The main screen first, without the area covered by the taskbar.
fn screens(app: &AppHandle) -> Vec<Screen> {
    let main = app.primary_monitor().ok().flatten();
    let all = app.available_monitors().unwrap_or_default();
    let mut screens: Vec<Screen> = main
        .iter()
        .chain(&all)
        .map(|m| {
            let area = m.work_area();
            Screen {
                x: area.position.x,
                y: area.position.y,
                width: area.size.width as i32,
                height: area.size.height as i32,
                scale: m.scale_factor(),
            }
        })
        .collect();
    if screens.len() > 1 {
        let first = screens[0];
        let mut seen = false;
        screens.retain(|s| *s != first || !std::mem::replace(&mut seen, true));
    }
    screens
}

fn colour(hex: &str) -> Color {
    let part = |at| {
        hex.get(at..at + 2)
            .and_then(|s| u8::from_str_radix(s, 16).ok())
            .unwrap_or(255)
    };
    Color(part(1), part(3), part(5), 255)
}

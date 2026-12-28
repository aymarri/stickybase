//! One window for each note: opening, placing, showing and hiding.

use crate::{
    desktop, find,
    notes::{Frame, Note, OnScreen, MIN_HEIGHT, MIN_WIDTH},
    placement::{self, can_reach, place, Screen},
    state::App,
};
use std::{sync::mpsc::channel, thread, time::Duration};
use tauri::{
    window::Color, AppHandle, Emitter, LogicalSize, Manager, Monitor, PhysicalPosition, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder, Window, WindowEvent,
};

/// How often to check that a note got the keyboard, and how often in a row it must have it.
const FOCUS_CHECKS: u32 = 30;
const FOCUS_QUIET: u32 = 5;

pub fn id_of(label: &str) -> Option<u64> {
    label.strip_prefix("note-")?.parse().ok()
}

pub fn label(id: u64) -> String {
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

/// Makes a note with one item on it, and leaves the keyboard where it is.
pub fn new_note_with(app: &AppHandle, text: String) -> tauri::Result<u64> {
    let note = app.state::<App>().change(|board| board.add_with(text));
    open(app, &note, false)?;
    Ok(note.id)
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
        .additional_browser_args(&crate::probe::args())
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
    let (id, frame, locked) = (note.id, note.frame.clone(), note.content.locked);
    window.clone().run_on_main_thread(move || {
        let state = app.state::<App>();
        let (size, screens) = ((frame.width, frame.height), screens(&app));
        let home = placement::home(&frame, &screens);
        let at = home.unwrap_or_else(|| {
            let placed = state.lock().placed.clone();
            let others = notes(&app).into_iter().filter(|(n, _)| placed.contains(n));
            let others: Vec<_> = others.filter_map(|(_, w)| position(&w)).collect();
            place(frame.position, size, &screens, &others)
        });
        move_to(&window, at, size);
        let _ = desktop::attach(&window);
        let _ = desktop::set_locked(&window, locked);
        let hidden = {
            let mut inner = state.lock();
            inner.placed.insert(id);
            inner.hidden
        };
        if frame.position.is_none() {
            remember(&window);
        } else if home.is_some() && frame.screen.is_none() {
            // From an older version, which did not save the screen. Nobody changed
            // anything, so this can wait for the next change to be saved.
            if let Some(frame) = frame_of(&window) {
                state.change_quietly(|board| {
                    board.set_frame(id, frame);
                });
            }
        }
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

/// Shows a note that may be behind other windows, and gives it the keyboard. `asker` is the
/// window "Find or add", where that was asked. It closes.
/// Takes a moment, so it must not be called on the main thread.
pub fn go_to(app: &AppHandle, note: &WebviewWindow, asker: &WebviewWindow) {
    show_all(app);
    // First, so that showing the desktop does not minimise it and bring it back later.
    find::put_away(asker);
    for checks in 0..desktop::UNCOVER_CHECKS {
        let note = note.clone();
        let free = on_main_thread(app, move || desktop::uncover(&note, checks));
        if free != Some(false) {
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }
    // The desktop takes the keyboard itself, at some moment after it is shown.
    let mut quiet = 0;
    for _ in 0..FOCUS_CHECKS {
        let note = note.clone();
        let has_it = on_main_thread(app, move || desktop::take_keyboard(&note));
        quiet = if has_it == Some(false) { 0 } else { quiet + 1 };
        if quiet == FOCUS_QUIET {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
}

/// Waits for the answer. None when the app is closing.
fn on_main_thread<T: Send + 'static>(
    app: &AppHandle,
    ask: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    let (tell, answer) = channel();
    app.run_on_main_thread(move || drop(tell.send(ask())))
        .ok()?;
    answer.recv().ok()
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
        if can_reach(to, size, &screens(window.app_handle())) {
            move_to(window, to, size);
            remember(window);
        }
    }
    if grow != (0, 0) {
        let width = (size.0 + f64::from(grow.0)).max(MIN_WIDTH);
        let height = (size.1 + f64::from(grow.1)).max(MIN_HEIGHT);
        let _ = window.set_size(LogicalSize::new(width, height));
        remember(window);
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
    // A window can shift a little when it gets the scale of another screen.
    if position(window) != Some(at) {
        let _ = window.set_position(PhysicalPosition::new(at.0, at.1));
    }
}

fn position(window: &WebviewWindow) -> Option<(i32, i32)> {
    window.outer_position().ok().map(|at| (at.x, at.y))
}

/// After the screens have changed: puts each note where a person left it, or somewhere it
/// can be seen while that place is gone. Never changes what is saved.
pub fn settle(app: &AppHandle) {
    let screens = screens(app);
    if screens.is_empty() {
        return;
    }
    let state = app.state::<App>();
    let mut taken = Vec::new();
    let mut without_home = Vec::new();
    for (id, window) in notes(app) {
        let (Some(note), Some(at)) = (state.note(id), position(&window)) else {
            continue;
        };
        let size = (note.frame.width, note.frame.height);
        match placement::home(&note.frame, &screens) {
            Some(home) => {
                if at != home || logical_size(&window) != Some(size) {
                    move_to(&window, home, size);
                }
                taken.push(home);
            }
            None => without_home.push((window, at, size)),
        }
    }
    for (window, at, size) in without_home {
        let to = place(Some(at), size, &screens, &taken);
        if to != at {
            move_to(&window, to, size);
        }
        taken.push(to);
    }
}

/// Makes the open notes match the saved ones, after a copy has replaced them.
/// Creates windows, so it must not be called from a menu or a command that is not async.
pub fn reload_all(app: &AppHandle) -> tauri::Result<()> {
    close_deleted(app);
    let notes = app.state::<App>().lock().board.notes.clone();
    for note in &notes {
        let Some(window) = app.get_webview_window(&label(note.id)) else {
            open(app, note, false)?;
            continue;
        };
        let locked = note.content.locked;
        let for_window = window.clone();
        window.run_on_main_thread(move || drop(desktop::set_locked(&for_window, locked)))?;
        app.emit_to(label(note.id), "reload", ())?;
    }
    let handle = app.clone();
    app.run_on_main_thread(move || settle(&handle))
}

/// Closes the windows of notes that no longer exist.
pub fn close_deleted(app: &AppHandle) {
    let state = app.state::<App>();
    for (id, window) in notes(app) {
        if state.note(id).is_none() && !state.lock().blocked {
            let _ = window.destroy();
        }
    }
}

pub fn on_event(window: &Window, event: &WindowEvent) {
    match event {
        // Alt+F4 must not lose a note. Notes are deleted with their own button.
        WindowEvent::CloseRequested { api, .. } if id_of(window.label()).is_some() => {
            api.prevent_close();
        }
        // This comes for every move, also when the app or the system moves a note.
        WindowEvent::Moved(_) | WindowEvent::Resized(_) if desktop::person_is_moving() => {
            if let Some(window) = window.app_handle().get_webview_window(window.label()) {
                remember(&window);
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

/// Saves where a note is. Only for when a person has put it there.
pub fn remember(window: &WebviewWindow) {
    let (Some(id), Some(frame)) = (id_of(window.label()), frame_of(window)) else {
        return;
    };
    let state = window.state::<App>();
    {
        let inner = state.lock();
        let same = inner.board.note(id).is_none_or(|n| n.frame == frame);
        if same || !inner.placed.contains(&id) {
            return;
        }
    }
    state.change(|board| board.set_frame(id, frame));
}

/// Something other than the mouse moved a note, and no screen came or went. When it is on
/// another screen now, a person did that with the keys that Windows has for it.
pub fn moved_otherwise(window: &WebviewWindow) {
    let app = window.app_handle();
    let note = id_of(window.label()).and_then(|id| app.state::<App>().note(id));
    let (Some(note), Ok(Some(now))) = (note, window.current_monitor()) else {
        return;
    };
    if placement::was_sent_away(&note.frame, &whole(&now), &screens(app)) {
        remember(window);
    }
}

/// The display scale changed, so the note got a new size and with that a new place. That is
/// where it belongs from now on, unless it was only there while its own screen is gone.
pub fn rescaled(window: &WebviewWindow, before: (i32, i32)) {
    let app = window.app_handle();
    let note = id_of(window.label()).and_then(|id| app.state::<App>().note(id));
    if note.is_some_and(|n| placement::home(&n.frame, &screens(app)) == Some(before)) {
        remember(window);
    }
}

fn frame_of(window: &WebviewWindow) -> Option<Frame> {
    let (width, height) = logical_size(window)?;
    let monitor = window.current_monitor().ok().flatten();
    Some(Frame {
        position: Some(position(window)?),
        width,
        height,
        screen: monitor.as_ref().map(whole),
    })
}

fn whole(monitor: &Monitor) -> OnScreen {
    let (at, size) = (monitor.position(), monitor.size());
    OnScreen {
        id: desktop::screen_id(monitor.name().map_or("", |name| name)),
        x: at.x,
        y: at.y,
        width: size.width as i32,
        height: size.height as i32,
    }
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
                whole: whole(m),
                x: area.position.x,
                y: area.position.y,
                width: area.size.width as i32,
                height: area.size.height as i32,
                scale: m.scale_factor(),
            }
        })
        .collect();
    if screens.len() > 1 {
        let first = screens[0].clone();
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

//! macOS: a window level just above the desktop icons.
//! Not yet tested by a person on a real Mac.

use super::Told;
use crate::{
    notes::{LABEL_SIZE, MIN_HEIGHT, MIN_WIDTH},
    state::App,
};
use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSColor, NSEvent, NSWindow, NSWindowCollectionBehavior};
use std::{thread, time::Duration};
use tauri::{window::Color, AppHandle, LogicalSize, Manager, WebviewWindow};

/// How often to look whether a screen was added or removed.
const LOOK_EVERY: Duration = Duration::from_secs(3);

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGWindowLevelForKey(key: i32) -> i32;
}

const DESKTOP_ICON_WINDOW_LEVEL_KEY: i32 = 18;

pub fn start(app: &AppHandle, told: Told) {
    // No Dock icon and no entry in the app switcher.
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
    let app = app.clone();
    thread::spawn(move || {
        let look = || {
            let screens = app.available_monitors().unwrap_or_default().into_iter();
            screens
                .map(|s| (*s.position(), *s.size()))
                .collect::<Vec<_>>()
        };
        let mut before = look();
        // Looking twice gives macOS time to finish moving things around.
        let mut changed = false;
        loop {
            thread::sleep(LOOK_EVERY);
            let now = look();
            if now != before {
                (before, changed) = (now, true);
            } else if changed {
                changed = false;
                let handle = app.clone();
                let _ = app.run_on_main_thread(move || (told.screens_changed)(&handle));
            }
        }
    });
}

/// macOS does not say who moves a window, but a person needs the mouse button for it.
pub fn person_is_moving() -> bool {
    NSEvent::pressedMouseButtons() != 0
}

pub fn screen_id(name: &str) -> String {
    name.into()
}

pub fn attach(window: &WebviewWindow) -> tauri::Result<()> {
    with(window, |w| {
        let icons = unsafe { CGWindowLevelForKey(DESKTOP_ICON_WINDOW_LEVEL_KEY) };
        w.setLevel(icons as isize + 1);
        w.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle,
        );
    })
}

pub fn set_locked(window: &WebviewWindow, locked: bool) -> tauri::Result<()> {
    window.set_resizable(!locked)
}

/// Lets a note become as small as a label, which nobody can resize.
pub fn set_label(window: &WebviewWindow, is_label: bool) -> tauri::Result<()> {
    let (width, height) = if is_label {
        LABEL_SIZE
    } else {
        (MIN_WIDTH, MIN_HEIGHT)
    };
    window.set_min_size(Some(LogicalSize::new(width, height)))?;
    let id = crate::windows::id_of(window.label());
    let note = id.and_then(|id| window.state::<App>().note(id));
    let locked = note.is_some_and(|note| note.content.locked);
    window.set_resizable(!is_label && !locked)
}

/// Lets the wallpaper show through where the page leaves the background out.
pub fn set_see_through(window: &WebviewWindow, on: bool, paper: Color) -> tauri::Result<()> {
    if !on {
        window.set_background_color(Some(paper))?;
    }
    with(window, move |w| {
        w.setOpaque(!on);
        if on {
            w.setBackgroundColor(Some(&NSColor::clearColor()));
            // Otherwise clicks go through where nothing is drawn. Saying it once is enough.
            w.setIgnoresMouseEvents(false);
        }
    })
}

/// Someone started to drag a label, at a place in it that only Windows needs to know.
pub fn drag_label(window: &WebviewWindow, _held: (f64, f64)) -> tauri::Result<()> {
    window.start_dragging()
}

pub fn show(window: &WebviewWindow, focus: bool) -> tauri::Result<()> {
    with(window, |w| w.orderFrontRegardless())?;
    if focus {
        window.set_focus()?;
    }
    Ok(())
}

pub fn hide(window: &WebviewWindow) -> tauri::Result<()> {
    with(window, |w| w.orderOut(None))
}

/// Hides the other apps, which is always enough.
pub fn uncover(_note: &WebviewWindow, _checks: u32) -> bool {
    if let Some(main) = MainThreadMarker::new() {
        NSApplication::sharedApplication(main).hideOtherApplications(None);
    }
    true
}

/// Gives a note the keyboard.
pub fn take_keyboard(note: &WebviewWindow) -> bool {
    let _ = show(note, true);
    true
}

/// Only Windows has keyboards that use the same keys for letters and for shortcuts.
pub fn letter_of(_keys: &str) -> Option<String> {
    None
}

pub fn report() -> String {
    "macOS: no extra details.".into()
}

fn with(window: &WebviewWindow, f: impl FnOnce(&NSWindow)) -> tauri::Result<()> {
    let pointer = window.ns_window()?.cast::<NSWindow>();
    // Safety: Tauri returns the live NSWindow of this window, and callers are on the main thread.
    if let Some(ns_window) = unsafe { pointer.as_ref() } {
        f(ns_window);
    }
    Ok(())
}

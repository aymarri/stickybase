//! macOS: a window level just above the desktop icons.
//! Not yet tested by a person on a real Mac.

use objc2_app_kit::{NSWindow, NSWindowCollectionBehavior};
use tauri::{AppHandle, WebviewWindow};

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGWindowLevelForKey(key: i32) -> i32;
}

const DESKTOP_ICON_WINDOW_LEVEL_KEY: i32 = 18;

pub fn start(app: &AppHandle, _screens_changed: fn(&AppHandle)) {
    // No Dock icon and no entry in the app switcher.
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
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

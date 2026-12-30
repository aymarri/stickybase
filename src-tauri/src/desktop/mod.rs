//! Keeps note windows on the desktop: above the icons, below every app.
//! Each system has its own file with the same functions. Call them on the main thread.

#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod system;
#[cfg(windows)]
#[path = "windows.rs"]
mod system;
// Linux is not supported. This only lets the app be built and tested there.
#[cfg(not(any(windows, target_os = "macos")))]
#[path = "plain.rs"]
mod system;

pub use system::{
    attach, hide, letter_of, person_is_moving, report, screen_id, set_label, set_locked,
    set_see_through, show, start, take_keyboard, uncover,
};
use tauri::{AppHandle, WebviewWindow};

/// How many times to call `uncover` at most, with a tenth of a second in between.
pub const UNCOVER_CHECKS: u32 = 30;

/// A note's window as it was at another display scale.
#[cfg_attr(not(windows), allow(dead_code))]
pub struct Before {
    pub at: (i32, i32),
    /// How much wider and taller it was than what people can see of it.
    pub edge: (i32, i32),
    pub scale: f64,
}

/// What this part tells the rest of the app. All of it happens on the main thread.
#[derive(Clone, Copy)]
#[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
pub struct Told {
    /// Screens were added, removed or changed, and the system has had time to settle.
    pub screens_changed: fn(&AppHandle),
    /// A person finished moving or resizing a note.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub moved_by_person: fn(&WebviewWindow),
    /// A note was moved in another way, while no screen came or went.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub moved_otherwise: fn(&WebviewWindow),
    /// A note got another size because its display scale changed. It was like this before.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub rescaled: fn(&WebviewWindow, Before),
}

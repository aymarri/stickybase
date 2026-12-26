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

pub use system::{attach, hide, report, set_locked, show, start};

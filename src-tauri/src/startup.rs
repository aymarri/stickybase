//! Starting at login, for this user only.

use crate::state::App;
use auto_launch::{AutoLaunch, AutoLaunchBuilder, MacOSLaunchMode, WindowsEnableMode};
use tauri::{AppHandle, Manager};

/// Tells a start at login apart from one by a person.
const AT_LOGIN: &str = "--at-login";

pub fn is_at_login(args: &[String]) -> bool {
    args.iter().any(|arg| arg == AT_LOGIN)
}

fn entry() -> Option<AutoLaunch> {
    AutoLaunchBuilder::new()
        // The Windows uninstaller removes the entry with this name.
        .set_app_name("Stickybase")
        .set_app_path(std::env::current_exe().ok()?.to_str()?)
        .set_args(&[AT_LOGIN])
        // The default would register every user when run by an administrator.
        .set_windows_enable_mode(WindowsEnableMode::CurrentUser)
        .set_macos_launch_mode(MacOSLaunchMode::LaunchAgent)
        .build()
        .ok()
}

pub fn is_on() -> bool {
    entry().is_some_and(|e| e.is_enabled().unwrap_or(false))
}

pub fn set(on: bool) -> bool {
    entry().is_some_and(|e| if on { e.enable() } else { e.disable() }.is_ok())
}

/// Turns on start at login the first time the app runs. After that it is the user's choice.
pub fn set_up(app: &AppHandle) {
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
    if !configured {
        if set(true) {
            state.change(|board| board.startup_configured = true);
        }
    } else if is_on() {
        // Updates the entry in case the app was moved, or an older version made it.
        set(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_start_at_login_is_not_a_start_by_a_person() {
        let args = |list: &[&str]| list.iter().map(ToString::to_string).collect::<Vec<_>>();
        assert!(is_at_login(&args(&["stickybase.exe", "--at-login"])));
        assert!(!is_at_login(&args(&["stickybase.exe"])));
    }
}

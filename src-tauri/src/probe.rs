//! Temporary, for measuring memory. Reads STICKYBASE_PROBE, such as "find low suspend".

use tauri::{AppHandle, Manager, WebviewWindow};

pub fn on(name: &str) -> bool {
    std::env::var("STICKYBASE_PROBE").is_ok_and(|v| v.split(' ').any(|p| p == name))
}

#[cfg(windows)]
fn say(line: &str) {
    use std::io::Write;
    let path = std::env::temp_dir().join("probe.txt");
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(file, "{line}");
    }
}

#[cfg(windows)]
pub fn start(app: &AppHandle) {
    use std::{collections::HashSet, thread, time::Duration};
    if !on("low") {
        return;
    }
    let app = app.clone();
    thread::spawn(move || {
        let mut done = HashSet::new();
        loop {
            thread::sleep(Duration::from_secs(10));
            for (label, window) in app.webview_windows() {
                if label.starts_with("note-") && done.insert(label.clone()) {
                    low(&window);
                }
            }
        }
    });
}

#[cfg(windows)]
fn low(window: &WebviewWindow) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
    };
    use windows::core::Interface;
    let _ = window.with_webview(|view| {
        let set = || unsafe {
            let web: ICoreWebView2_19 = view.controller().CoreWebView2()?.cast()?;
            web.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW)
        };
        say(&format!("low: {:?}", set()));
    });
}

#[cfg(windows)]
pub fn hidden(window: &WebviewWindow, hidden: bool) {
    use webview2_com::{
        Microsoft::Web::WebView2::Win32::ICoreWebView2_3, TrySuspendCompletedHandler,
    };
    use windows::core::Interface;
    if !on("suspend") {
        return;
    }
    let _ = window.with_webview(move |view| {
        let set = || unsafe {
            let controller = view.controller();
            controller.SetIsVisible(!hidden)?;
            let web: ICoreWebView2_3 = controller.CoreWebView2()?.cast()?;
            if !hidden {
                return web.Resume();
            }
            web.TrySuspend(&TrySuspendCompletedHandler::create(Box::new(
                |error, ok| {
                    say(&format!("suspended: {error:?} {ok:?}"));
                    Ok(())
                },
            )))
        };
        say(&format!("hidden {hidden}: {:?}", set()));
    });
}

#[cfg(not(windows))]
pub fn start(app: &AppHandle) {
    let _ = app.webview_windows();
}

#[cfg(not(windows))]
pub fn hidden(_window: &WebviewWindow, _hidden: bool) {}

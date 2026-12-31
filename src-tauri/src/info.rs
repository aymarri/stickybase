//! The window with Settings, Help and About. Unlike a note, it is an ordinary app window.

use crate::{desktop, state::App};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_opener::{open_path, open_url};

const LABEL: &str = "info";
const AUTHOR: &str = "https://github.com/aymarri";
const REPO: &str = "https://github.com/aymarri/stickybase";

/// Opens the window on a page, or switches to it when it is already open.
/// The page "update" is About, and looks for a new version as it opens.
/// Must not be called from a menu or a command that is not async: that freezes on Windows.
pub fn open(app: &AppHandle, page: &str) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(LABEL) {
        app.emit_to(LABEL, "page", page)?;
        window.unminimize()?;
        return window.set_focus();
    }
    let url = WebviewUrl::App(format!("info.html#{page}").into());
    let window = WebviewWindowBuilder::new(app, LABEL, url)
        .title("Stickybase")
        .inner_size(560.0, 640.0)
        .min_inner_size(360.0, 320.0)
        .center()
        .build()?;
    // Windows may leave the keyboard with the note that it was opened from.
    window.set_focus()
}

#[derive(Serialize)]
pub struct AppInfo {
    version: String,
    system: &'static str,
}

/// Builds for testing have the number of the next release, so they also name their commit.
fn version(app: &AppHandle) -> String {
    let version = &app.package_info().version;
    match option_env!("STICKYBASE_TEST_BUILD") {
        Some(commit) if !commit.is_empty() => format!("{version} (test build {commit})"),
        _ => version.to_string(),
    }
}

#[tauri::command]
pub fn app_info(app: AppHandle) -> AppInfo {
    AppInfo {
        version: version(&app),
        system: std::env::consts::OS,
    }
}

/// The only web pages the app can open. They open in the browser.
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Page {
    Source,
    Problem,
    Guide,
    Releases,
    Licence,
    Author,
}

#[tauri::command]
pub fn open_page(page: Page) -> Result<(), String> {
    let path = match page {
        Page::Author => return open_in_browser(AUTHOR),
        Page::Source => "",
        Page::Problem => "/issues/new/choose",
        // The guide of this version, so that it has everything the app has and nothing more.
        Page::Guide => concat!("/blob/v", env!("CARGO_PKG_VERSION"), "/docs/USER-GUIDE.md"),
        Page::Releases => "/releases",
        Page::Licence => "/blob/main/LICENSE",
    };
    open_in_browser(&format!("{REPO}{path}"))
}

pub fn open_in_browser(address: &str) -> Result<(), String> {
    open_url(address, None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_notes_folder(app: State<'_, App>) -> Result<(), String> {
    std::fs::create_dir_all(app.folder()).map_err(|e| e.to_string())?;
    open_path(app.folder(), None::<&str>).map_err(|e| e.to_string())
}

/// Writes a text file that helps to explain why a note is in the wrong place, and opens it.
#[tauri::command]
pub fn save_report(handle: AppHandle, app: State<'_, App>) -> Result<(), String> {
    let path = app.folder().join("desktop-report.txt");
    let version = version(&handle);
    let text = format!("Stickybase {version}\n\n{}", desktop::report());
    std::fs::create_dir_all(app.folder())
        .and_then(|()| std::fs::write(&path, text))
        .map_err(|e| e.to_string())?;
    open_path(path, None::<&str>).map_err(|e| e.to_string())
}

//! Windows: every note stays directly above the window that holds the desktop icons.
//!
//! Normally that window is at the very bottom, so a note is below every app.
//! Show Desktop (Win+D) on recent Windows 11 versions does not only minimise apps.
//! It also raises the desktop above ordinary windows, which would cover the notes.
//! A note then moves up to be directly above the desktop again. It is never
//! "always on top", so an app opened from there still covers it.

use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    ffi::c_void,
    fmt::Write,
    sync::OnceLock,
    time::Instant,
};
use tauri::{AppHandle, WebviewWindow};
use windows::{
    core::{w, PWSTR},
    Win32::{
        Foundation::{CloseHandle, HWND, LPARAM, LRESULT, WPARAM},
        Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED},
        System::Threading::{
            OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
            PROCESS_QUERY_LIMITED_INFORMATION,
        },
        UI::{
            Accessibility::{SetWinEventHook, HWINEVENTHOOK},
            Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
            WindowsAndMessaging::*,
        },
    },
};

const SUBCLASS: usize = 0x5B;
/// How often the order is checked when nothing seems to be happening.
const STEADY_MS: u32 = 1000;
/// Show Desktop is animated, so the order is checked often for a moment after a change.
const BURST_MS: u32 = 60;
const BURST_CHECKS: u32 = 25;
const LOG_LINES: usize = 200;

type ScreensChanged = fn(&AppHandle);
static APP: OnceLock<(AppHandle, ScreensChanged)> = OnceLock::new();

// All of this is used on the main thread only.
thread_local! {
    static NOTES: RefCell<Vec<HWND>> = const { RefCell::new(Vec::new()) };
    static LOCKED: RefCell<Vec<HWND>> = const { RefCell::new(Vec::new()) };
    static BURST: Cell<(usize, u32)> = const { Cell::new((0, 0)) };
    static LOG: RefCell<VecDeque<String>> = const { RefCell::new(VecDeque::new()) };
    static STARTED: Instant = Instant::now();
}

pub fn start(app: &AppHandle, screens_changed: ScreensChanged) {
    let _ = APP.set((app.clone(), screens_changed));
    unsafe {
        // Fires when another window comes to the front, which includes Show Desktop.
        let hook = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(on_foreground),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        );
        if hook.is_invalid() {
            log("could not watch for foreground changes");
        }
        SetTimer(None, 0, STEADY_MS, Some(on_steady));
    }
}

pub fn attach(window: &WebviewWindow) -> tauri::Result<()> {
    let hwnd = window.hwnd()?;
    unsafe {
        if !SetWindowSubclass(hwnd, Some(subclass), SUBCLASS, 0).as_bool() {
            log("could not attach to a note window");
        }
        // The subclass adds the tool window style, which keeps notes out of the
        // taskbar and Alt+Tab. Setting the style again makes it take effect.
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, tool_window(style as u32) as isize);
    }
    NOTES.with_borrow_mut(|n| n.push(hwnd));
    Ok(())
}

/// Stops a note from being moved or resized.
///
/// This does not use Tauri's `set_resizable`. Notes are shown without Tauri knowing,
/// because its own way of showing a window takes the keyboard from the current app.
/// Changing a window setting through Tauri would then hide the note.
pub fn set_locked(window: &WebviewWindow, locked: bool) -> tauri::Result<()> {
    let hwnd = window.hwnd()?;
    LOCKED.with_borrow_mut(|l| {
        l.retain(|h| *h != hwnd);
        if locked {
            l.push(hwnd);
        }
    });
    Ok(())
}

pub fn show(window: &WebviewWindow, focus: bool) -> tauri::Result<()> {
    let hwnd = window.hwnd()?;
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
    burst();
    if focus {
        // Tauri's `set_focus` does nothing here, because it thinks the note is hidden.
        let _ = unsafe { SetForegroundWindow(hwnd) };
    }
    Ok(())
}

pub fn hide(window: &WebviewWindow) -> tauri::Result<()> {
    unsafe {
        let _ = ShowWindow(window.hwnd()?, SW_HIDE);
    }
    Ok(())
}

unsafe extern "system" fn subclass(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    match message {
        // Clicking a note would normally bring it to the front. Change where it is going.
        WM_WINDOWPOSCHANGING => {
            let pos = &mut *(lparam.0 as *mut WINDOWPOS);
            if !pos.flags.contains(SWP_NOZORDER) {
                match place_above_desktop(hwnd) {
                    Some(after) => pos.hwndInsertAfter = after,
                    None => pos.flags |= SWP_NOZORDER,
                }
            }
        }
        WM_STYLECHANGING if wparam.0 as i32 == GWL_EXSTYLE.0 => {
            let styles = &mut *(lparam.0 as *mut STYLESTRUCT);
            styles.styleNew = tool_window(styles.styleNew);
        }
        // Notes cannot be minimised or maximised, by any route.
        WM_SYSCOMMAND if matches!((wparam.0 & 0xFFF0) as u32, SC_MINIMIZE | SC_MAXIMIZE) => {
            return LRESULT(0);
        }
        WM_SYSCOMMAND
            if matches!((wparam.0 & 0xFFF0) as u32, SC_MOVE | SC_SIZE)
                && LOCKED.with_borrow(|l| l.contains(&hwnd)) =>
        {
            return LRESULT(0);
        }
        WM_DISPLAYCHANGE => {
            if let Some((app, screens_changed)) = APP.get() {
                screens_changed(app);
            }
        }
        WM_NCDESTROY => {
            NOTES.with_borrow_mut(|n| n.retain(|h| *h != hwnd));
            LOCKED.with_borrow_mut(|l| l.retain(|h| *h != hwnd));
            let _ = RemoveWindowSubclass(hwnd, Some(subclass), SUBCLASS);
        }
        _ => {}
    }
    DefSubclassProc(hwnd, message, wparam, lparam)
}

fn tool_window(style: u32) -> u32 {
    (style | WS_EX_TOOLWINDOW.0) & !WS_EX_APPWINDOW.0 & !WS_EX_TOPMOST.0
}

unsafe extern "system" fn on_foreground(
    _hook: HWINEVENTHOOK,
    _event: u32,
    _hwnd: HWND,
    _object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    burst();
}

unsafe extern "system" fn on_steady(_: HWND, _: u32, _: usize, _: u32) {
    restack();
}

unsafe extern "system" fn on_burst(_: HWND, _: u32, id: usize, _: u32) {
    restack();
    let (timer, left) = BURST.get();
    if left <= 1 || timer != id {
        let _ = KillTimer(None, id);
        if timer == id {
            BURST.set((0, 0));
        }
    } else {
        BURST.set((timer, left - 1));
    }
}

fn burst() {
    restack();
    let (timer, _) = BURST.get();
    let timer = if timer == 0 {
        unsafe { SetTimer(None, 0, BURST_MS, Some(on_burst)) }
    } else {
        timer
    };
    BURST.set((timer, BURST_CHECKS));
}

/// Moves any note that is not directly above the desktop.
fn restack() {
    let notes = NOTES.with_borrow(Vec::clone);
    let Some(desktop) = desktop_window() else {
        return;
    };
    for &note in &notes {
        if !unsafe { IsWindowVisible(note) }.as_bool() || in_place(note, desktop, &notes) {
            continue;
        }
        let Some(after) = place_above_desktop(note) else {
            continue;
        };
        let moved = unsafe {
            SetWindowPos(
                note,
                Some(after),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            )
        };
        log(&format!(
            "moved a note back above the desktop, behind {}: {}",
            class_name(after),
            if moved.is_ok() { "ok" } else { "failed" }
        ));
    }
}

/// True when only other notes, or windows nobody can see, are between the note and the desktop.
fn in_place(note: HWND, desktop: HWND, notes: &[HWND]) -> bool {
    above(desktop)
        .take_while(|&h| h == note || notes.contains(&h) || !can_be_seen(h))
        .any(|h| h == note)
}

/// The window a note should be directly behind so that it lands just above the desktop.
/// None when the desktop cannot be found, for example while Explorer restarts.
fn place_above_desktop(note: HWND) -> Option<HWND> {
    let desktop = desktop_window()?;
    let notes = NOTES.with_borrow(Vec::clone);
    Some(
        above(desktop)
            .find(|h| *h != note && !notes.contains(h))
            .unwrap_or(HWND_TOP),
    )
}

/// Windows above this one, nearest first.
fn above(hwnd: HWND) -> impl Iterator<Item = HWND> {
    std::iter::successors(previous(hwnd), |&h| previous(h)).take(10_000)
}

fn previous(hwnd: HWND) -> Option<HWND> {
    unsafe { GetWindow(hwnd, GW_HWNDPREV) }.ok()
}

/// The top-level window that holds the desktop icons. Usually Progman, but it can be
/// a WorkerW, for example with wallpaper slideshows on Windows 10.
fn desktop_window() -> Option<HWND> {
    unsafe {
        let has_icons =
            |h: HWND| FindWindowExW(Some(h), None, w!("SHELLDLL_DefView"), None).is_ok();
        let shell = GetShellWindow();
        if !shell.is_invalid() && has_icons(shell) {
            return Some(shell);
        }
        let mut worker = FindWindowExW(None, None, w!("WorkerW"), None).ok();
        while let Some(h) = worker {
            if has_icons(h) {
                return Some(h);
            }
            worker = FindWindowExW(None, Some(h), w!("WorkerW"), None).ok();
        }
        (!shell.is_invalid()).then_some(shell)
    }
}

fn can_be_seen(hwnd: HWND) -> bool {
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return false;
        }
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            (&raw mut cloaked).cast::<c_void>(),
            size_of::<u32>() as u32,
        );
        cloaked == 0
    }
}

fn log(line: &str) {
    let at = STARTED.with(Instant::elapsed).as_secs_f32();
    LOG.with_borrow_mut(|log| {
        if log.len() == LOG_LINES {
            log.pop_front();
        }
        log.push_back(format!("{at:.2}s {line}"));
    });
}

/// Window order from front to back. Lists window classes and program names,
/// never window titles or note text.
pub fn report() -> String {
    let notes = NOTES.with_borrow(Vec::clone);
    let desktop = desktop_window();
    let mut out = String::from("Visible windows, front to back:\n");
    let mut next = unsafe { GetTopWindow(None) }.ok();
    while let Some(h) = next {
        if can_be_seen(h) {
            let mark = if notes.contains(&h) {
                "  <- note"
            } else if Some(h) == desktop {
                "  <- desktop"
            } else {
                ""
            };
            let _ = writeln!(out, "  {} [{}]{mark}", class_name(h), program(h));
        }
        next = unsafe { GetWindow(h, GW_HWNDNEXT) }.ok();
    }
    out.push_str("\nWhat Stickybase did, in seconds since it started:\n");
    LOG.with_borrow(|log| {
        for line in log {
            let _ = writeln!(out, "  {line}");
        }
    });
    out
}

fn class_name(hwnd: HWND) -> String {
    let mut buffer = [0u16; 256];
    let length = unsafe { GetClassNameW(hwnd, &mut buffer) };
    String::from_utf16_lossy(&buffer[..length.max(0) as usize])
}

fn program(hwnd: HWND) -> String {
    unsafe {
        let mut id = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut id));
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id) else {
            return "?".into();
        };
        let mut buffer = [0u16; 1024];
        let mut length = buffer.len() as u32;
        let found = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut length,
        );
        let _ = CloseHandle(process);
        if found.is_err() {
            return "?".into();
        }
        let path = String::from_utf16_lossy(&buffer[..length as usize]);
        // Only the file name: the full path can contain the user's name.
        path.rsplit('\\').next().unwrap_or("?").to_string()
    }
}

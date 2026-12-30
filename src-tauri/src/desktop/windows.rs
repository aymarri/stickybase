//! Windows: every note stays directly above the window that holds the desktop icons.
//!
//! Normally that window is at the very bottom, so a note is below every app.
//! Show Desktop (Win+D) on recent Windows 11 versions does not only minimise apps.
//! It also raises the desktop above ordinary windows, which would cover the notes.
//! A note then moves up to be directly above the desktop again. It is never
//! "always on top", so an app opened from there still covers it.

use super::{Before, Told};
use crate::placement::{after_scaling, Border, Rect};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    ffi::c_void,
    fmt::Write,
    sync::OnceLock,
    time::Instant,
};
use tauri::{window::Color, AppHandle, Manager, WebviewWindow};
use windows::{
    core::{w, Result, HSTRING, PWSTR},
    Win32::{
        Foundation::{CloseHandle, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
        Graphics::Dwm::{
            DwmEnableBlurBehindWindow, DwmGetWindowAttribute, DWMWA_CLOAKED, DWM_BB_BLURREGION,
            DWM_BB_ENABLE, DWM_BLURBEHIND,
        },
        Graphics::Gdi::{
            CreateRectRgn, DeleteObject, EnumDisplayDevicesW, GetMonitorInfoW, MonitorFromWindow,
            DISPLAY_DEVICEW, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST,
        },
        System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER},
        System::Threading::{
            GetCurrentThreadId, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
            PROCESS_QUERY_LIMITED_INFORMATION,
        },
        UI::{
            Accessibility::{SetWinEventHook, HWINEVENTHOOK},
            HiDpi::{GetDpiForMonitor, GetDpiForWindow, MDT_EFFECTIVE_DPI},
            Input::KeyboardAndMouse::{
                GetAsyncKeyState, GetKeyboardLayoutList, MapVirtualKeyExW, SendInput, ToUnicodeEx,
                HKL, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
                KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC, VIRTUAL_KEY, VK_CONTROL, VK_ESCAPE, VK_LBUTTON,
                VK_LCONTROL, VK_MENU, VK_RBUTTON, VK_RMENU, VK_SHIFT,
            },
            Shell::{
                DefSubclassProc, IShellDispatch4, RemoveWindowSubclass, SetWindowSubclass, Shell,
            },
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
/// While a label is held, how often to look whether Windows is still dragging it.
const HOLD_MS: u32 = 15;
const HOLD_TIMER: usize = 0x5B01;
/// Screens go and come back one by one, and Windows moves windows around in between.
const SETTLE_MS: u32 = 1500;
/// How many of the steady checks to wait after a note was moved.
const QUIET_CHECKS: u32 = 3;
const LOG_LINES: usize = 200;

static APP: OnceLock<(AppHandle, Told)> = OnceLock::new();

// All of this is used on the main thread only.
thread_local! {
    static NOTES: RefCell<Vec<HWND>> = const { RefCell::new(Vec::new()) };
    static LOCKED: RefCell<Vec<HWND>> = const { RefCell::new(Vec::new()) };
    /// Notes that are shrunk to a label.
    static LABELS: RefCell<Vec<HWND>> = const { RefCell::new(Vec::new()) };
    /// Notes that were moved to pick up a display scale, and that scale.
    static RESCALED: RefCell<Vec<(HWND, u32)>> = const { RefCell::new(Vec::new()) };
    /// Where a note was when a person started to move or resize it.
    static MOVING: Cell<Option<(HWND, Rect)>> = const { Cell::new(None) };
    /// The label that is being dragged, and how far from its corner the pointer holds it.
    static HELD: Cell<Option<(HWND, (i32, i32))>> = const { Cell::new(None) };
    /// Notes that moved, and how many quiet checks ago. Windows also moves windows when a
    /// screen comes or goes, and says so only a little later.
    static MOVED: RefCell<Vec<(HWND, u32)>> = const { RefCell::new(Vec::new()) };
    /// The timer that runs while the screens are changing.
    static SETTLING: Cell<usize> = const { Cell::new(0) };
    static BURST: Cell<(usize, u32)> = const { Cell::new((0, 0)) };
    static LOG: RefCell<VecDeque<String>> = const { RefCell::new(VecDeque::new()) };
    static STARTED: Instant = Instant::now();
}

pub fn start(app: &AppHandle, told: Told) {
    let _ = APP.set((app.clone(), told));
    unsafe {
        // Another window coming to the front, which includes Show Desktop. That says nothing
        // when the desktop was already in front, but it does minimise the other windows.
        for (first, last) in [
            (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
            (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
        ] {
            let hook = SetWinEventHook(
                first,
                last,
                None,
                Some(on_change),
                0,
                0,
                WINEVENT_OUTOFCONTEXT,
            );
            if hook.is_invalid() {
                log("could not watch for changes to other windows");
            }
        }
        SetTimer(None, 0, STEADY_MS, Some(on_steady));
    }
}

/// Windows says when a person starts and stops moving a window, so there is no need to guess.
pub fn person_is_moving() -> bool {
    false
}

/// The name of the monitor itself. A name such as "DISPLAY2" can go to another monitor
/// when they are plugged in again.
pub fn screen_id(name: &str) -> String {
    /// EDD_GET_DEVICE_INTERFACE_NAME
    const FULL_NAME: u32 = 1;
    let mut device = DISPLAY_DEVICEW {
        cb: size_of::<DISPLAY_DEVICEW>() as u32,
        ..Default::default()
    };
    let found = unsafe { EnumDisplayDevicesW(&HSTRING::from(name), 0, &mut device, FULL_NAME) };
    let id = String::from_utf16_lossy(&device.DeviceID);
    let id = id.trim_end_matches('\0');
    if found.as_bool() && !id.is_empty() {
        id.into()
    } else {
        name.into()
    }
}

/// The note with this window, and what to tell the rest of the app about it.
fn note_window(hwnd: HWND) -> Option<(WebviewWindow, &'static Told)> {
    let (app, told) = APP.get()?;
    let mut windows = app.webview_windows().into_values();
    let window = windows.find(|w| w.hwnd().is_ok_and(|h| h == hwnd))?;
    Some((window, told))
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

/// Someone started to drag a label, at this place in it in logical pixels. The pointer has moved
/// on by now, and with a quick movement it is no longer above the label. It also moves on until
/// Windows takes over, so the label is put under it again at every step.
pub fn drag_label(window: &WebviewWindow, held: (f64, f64)) -> tauri::Result<()> {
    let (hwnd, scale) = (window.hwnd()?, window.scale_factor()?);
    let (outer, page) = (window.outer_position()?, window.inner_position()?);
    let px = |v: f64| (v * scale).round() as i32;
    let held = (px(held.0) + page.x - outer.x, px(held.1) + page.y - outer.y);
    HELD.set(Some((hwnd, held)));
    unsafe { SetTimer(Some(hwnd), HOLD_TIMER, HOLD_MS, None) };
    put_under_pointer(hwnd);
    if let Some((window, told)) = note_window(hwnd) {
        // In case the button is already up, because then Windows has nothing more to report.
        (told.moved_by_person)(&window);
    }
    window.start_dragging()
}

/// Windows sometimes ends a drag while the button is still down, never starts it, or starts it
/// and then doesn't move the label. So the label is put under the pointer from here as well.
fn keep_dragging(hwnd: HWND) {
    let is_held = HELD.get().is_some_and(|(h, _)| h == hwnd);
    if is_held && still_dragging() {
        return put_under_pointer(hwnd);
    }
    if MOVING.get().is_some_and(|(h, _)| h == hwnd) {
        // Windows is about to say that it is over.
        return;
    }
    let _ = unsafe { KillTimer(Some(hwnd), HOLD_TIMER) };
    if !is_held {
        return;
    }
    HELD.set(None);
    if let Some((window, told)) = note_window(hwnd) {
        (told.moved_by_person)(&window);
    }
    // Tauri starts no other drag until it hears that this one is over.
    unsafe { SendMessageW(hwnd, WM_EXITSIZEMOVE, None, None) };
}

/// The button is down, and nobody pressed Escape to put the label back.
fn still_dragging() -> bool {
    let is_down = |key: VIRTUAL_KEY| unsafe { GetAsyncKeyState(key.0.into()) } < 0;
    let is_swapped = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0;
    is_down(if is_swapped { VK_RBUTTON } else { VK_LBUTTON }) && !is_down(VK_ESCAPE)
}

/// Where the label that is being dragged belongs now. None for anything else.
fn under_pointer(hwnd: HWND) -> Option<(i32, i32)> {
    let (_, held) = HELD.get().filter(|(h, _)| *h == hwnd)?;
    let mut at = POINT::default();
    unsafe { GetCursorPos(&mut at) }.ok()?;
    Some((at.x - held.0, at.y - held.1))
}

fn put_under_pointer(hwnd: HWND) {
    if let Some((x, y)) = under_pointer(hwnd) {
        let flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_NOSIZE;
        let _ = unsafe { SetWindowPos(hwnd, None, x, y, 0, 0, flags) };
    }
}

/// Lets the wallpaper show through where the page leaves the background out. Only the notes
/// that need it get this, so nothing changes for the others. `paper` is their colour.
pub fn set_see_through(window: &WebviewWindow, on: bool, paper: Color) -> tauri::Result<()> {
    let hwnd = window.hwnd()?;
    unsafe {
        // The same as Tauri does for a window that is see-through from the start: Windows
        // blurs an area of no size, and then takes black for "nothing here".
        let nowhere = CreateRectRgn(0, 0, -1, -1);
        let blur = DWM_BLURBEHIND {
            dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION,
            fEnable: on.into(),
            hRgnBlur: nowhere,
            fTransitionOnMaximized: false.into(),
        };
        if DwmEnableBlurBehindWindow(hwnd, &blur).is_err() {
            log("could not make a note see-through");
        }
        let _ = DeleteObject(nowhere.into());
    }
    // This one does not hide the note: it only stores the colour and paints again.
    window.set_background_color(Some(if on { Color(0, 0, 0, 0) } else { paper }))
}

/// Lets a note become as small as a label, which nobody can resize. Doesn't use Tauri's smallest
/// size, for the same reason as above.
pub fn set_label(window: &WebviewWindow, is_label: bool) -> tauri::Result<()> {
    let hwnd = window.hwnd()?;
    HELD.set(None);
    LABELS.with_borrow_mut(|l| {
        l.retain(|h| *h != hwnd);
        if is_label {
            l.push(hwnd);
        }
    });
    // Tauri puts an invisible window over the top edge for resizing. On a label it would only
    // take clicks away.
    unsafe {
        if let Ok(edges) = FindWindowExW(Some(hwnd), None, w!("TAURI_DRAG_RESIZE_BORDERS"), None) {
            let _ = ShowWindow(edges, if is_label { SW_HIDE } else { SW_SHOWNA });
        }
    }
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

/// Makes sure that a note can be seen, step by step. Gives true once it can.
pub fn uncover(note: &WebviewWindow, checks: u32) -> bool {
    let Ok(note) = note.hwnd() else {
        return true;
    };
    if !is_covered(note) {
        return true;
    }
    // The first is the same as Win+D, so pressing that brings everything back. It can also
    // go the wrong way, when Windows thinks that the desktop is already shown.
    let done = match checks {
        0 => shell(|s| unsafe { s.ToggleDesktop() }),
        15 => shell(|s| unsafe { s.MinimizeAll() }),
        _ => return false,
    };
    log(&format!(
        "showed the desktop, step {checks}: {}",
        if done.is_ok() { "ok" } else { "failed" }
    ));
    false
}

/// Gives a note the keyboard. Says whether it already had it.
pub fn take_keyboard(note: &WebviewWindow) -> bool {
    let Ok(note) = note.hwnd() else {
        return true;
    };
    unsafe {
        if GetForegroundWindow() == note {
            return true;
        }
        let _ = SetForegroundWindow(note);
        if GetForegroundWindow() != note {
            // Windows refuses this to an app that is not in front, which is the desktop now.
            // Its documentation says that it allows it after someone presses Alt.
            let alt = |flags| INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VK_MENU,
                        dwFlags: flags,
                        ..Default::default()
                    },
                },
            };
            let press = [alt(KEYBD_EVENT_FLAGS(0)), alt(KEYEVENTF_KEYUP)];
            SendInput(&press, size_of::<INPUT>() as i32);
            let _ = SetForegroundWindow(note);
        }
    }
    false
}

fn shell(ask: impl FnOnce(&IShellDispatch4) -> Result<()>) -> Result<()> {
    // Tauri has already started COM on this thread.
    let shell: IShellDispatch4 = unsafe { CoCreateInstance(&Shell, None, CLSCTX_INPROC_SERVER)? };
    ask(&shell)
}

/// Whether another app, or the desktop itself, hides a part of the note.
fn is_covered(note: HWND) -> bool {
    let Some(at) = rect(note) else {
        return false;
    };
    above(note).any(|h| {
        // Windows let clicks through when they only draw something on top of everything.
        let style = unsafe { GetWindowLongPtrW(h, GWL_EXSTYLE) } as u32;
        can_be_seen(h)
            && style & WS_EX_TRANSPARENT.0 == 0
            && class_name(h) != "Shell_TrayWnd"
            && !NOTES.with_borrow(|n| n.contains(&h))
            && rect(h).is_some_and(|r| overlap(at, r))
    })
}

/// Windows have an invisible border, so a small overlap does not count.
fn overlap(a: Rect, b: Rect) -> bool {
    const BORDER: i32 = 12;
    let along = |a: i32, a_size: i32, b: i32, b_size: i32| (a + a_size).min(b + b_size) - a.max(b);
    along(a.0, a.2, b.0, b.2) > BORDER && along(a.1, a.3, b.1, b.3) > BORDER
}

/// The letter that these keys type on one of this computer's keyboards. Many keyboards have
/// an AltGr key for extra letters, and Windows treats that as Ctrl and Alt together.
pub fn letter_of(keys: &str) -> Option<String> {
    let has = |name: &str| keys.split('+').any(|k| k.eq_ignore_ascii_case(name));
    let key = keys.rsplit('+').next()?;
    let key = key.strip_prefix("Key").or(key.strip_prefix("Digit"))?;
    let key = u32::from(*key.as_bytes().first()?);
    if !has("Alt") || !(has("Control") || has("CommandOrControl")) {
        return None;
    }
    let mut state = [0u8; 256];
    for held in [VK_CONTROL, VK_LCONTROL, VK_MENU, VK_RMENU] {
        state[usize::from(held.0)] = 0x80;
    }
    if has("Shift") {
        state[usize::from(VK_SHIFT.0)] = 0x80;
    }
    let mut keyboards = [HKL::default(); 32];
    let count = unsafe { GetKeyboardLayoutList(Some(&mut keyboards)) };
    keyboards.iter().take(count.max(0) as usize).find_map(|&k| {
        /// Leaves accents that someone is typing alone.
        const KEEP_STATE: u32 = 4;
        let mut typed = [0u16; 8];
        let length = unsafe {
            let code = MapVirtualKeyExW(key, MAPVK_VK_TO_VSC, Some(k));
            ToUnicodeEx(key, code, &state, &mut typed, KEEP_STATE, Some(k))
        };
        // Below zero for an accent that waits for a letter.
        let length = (length.unsigned_abs() as usize).min(typed.len());
        let text = String::from_utf16_lossy(&typed[..length]);
        (!text.is_empty() && !text.chars().any(char::is_control)).then_some(text)
    })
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
        WM_SYSCOMMAND if (wparam.0 & 0xFFF0) as u32 == SC_SIZE && is_label(hwnd) => {
            return LRESULT(0);
        }
        // Tauri answers with the smallest size of a note.
        WM_GETMINMAXINFO if is_label(hwnd) => {
            let result = DefSubclassProc(hwnd, message, wparam, lparam);
            (*(lparam.0 as *mut MINMAXINFO)).ptMinTrackSize = POINT { x: 1, y: 1 };
            return result;
        }
        // The edges are for resizing. On a label they are only edges.
        WM_NCHITTEST if is_label(hwnd) => {
            let part = DefSubclassProc(hwnd, message, wparam, lparam);
            let is_edge = (HTLEFT..=HTBOTTOMRIGHT).contains(&(part.0 as u32));
            return if is_edge {
                LRESULT(HTBORDER as isize)
            } else {
                part
            };
        }
        WM_SYSCOMMAND
            if matches!((wparam.0 & 0xFFF0) as u32, SC_MOVE | SC_SIZE)
                && LOCKED.with_borrow(|l| l.contains(&hwnd)) =>
        {
            return LRESULT(0);
        }
        WM_WINDOWPOSCHANGED => {
            let pos = &*(lparam.0 as *const WINDOWPOS);
            if !pos.flags.contains(SWP_NOMOVE) {
                MOVED.with_borrow_mut(|m| {
                    m.retain(|(h, _)| *h != hwnd);
                    m.push((hwnd, 0));
                });
            }
        }
        WM_ENTERSIZEMOVE => {
            MOVING.set(rect(hwnd).map(|at| (hwnd, at)));
            put_under_pointer(hwnd);
        }
        WM_MOVING => {
            if let Some((x, y)) = under_pointer(hwnd) {
                // Safety: Windows sends the place that the window is about to get.
                let to = unsafe { &mut *(lparam.0 as *mut RECT) };
                (to.right, to.bottom) = (x + to.right - to.left, y + to.bottom - to.top);
                (to.left, to.top) = (x, y);
                return LRESULT(1);
            }
        }
        WM_EXITSIZEMOVE => {
            // A click on the bar also comes here, without a move.
            if !still_dragging() {
                HELD.set(None);
            }
            let before = MOVING.take();
            if before.is_some() && before != rect(hwnd).map(|at| (hwnd, at)) {
                if let Some((window, told)) = note_window(hwnd) {
                    (told.moved_by_person)(&window);
                }
            }
        }
        WM_TIMER if wparam.0 == HOLD_TIMER => {
            keep_dragging(hwnd);
            return LRESULT(0);
        }
        WM_DISPLAYCHANGE => wait_for_screens(),
        WM_NCDESTROY => {
            NOTES.with_borrow_mut(|n| n.retain(|h| *h != hwnd));
            LOCKED.with_borrow_mut(|l| l.retain(|h| *h != hwnd));
            LABELS.with_borrow_mut(|l| l.retain(|h| *h != hwnd));
            RESCALED.with_borrow_mut(|r| r.retain(|(h, _)| *h != hwnd));
            MOVED.with_borrow_mut(|m| m.retain(|(h, _)| *h != hwnd));
            let _ = RemoveWindowSubclass(hwnd, Some(subclass), SUBCLASS);
        }
        _ => {}
    }
    DefSubclassProc(hwnd, message, wparam, lparam)
}

fn is_label(hwnd: HWND) -> bool {
    LABELS.with_borrow(|l| l.contains(&hwnd))
}

fn tool_window(style: u32) -> u32 {
    (style | WS_EX_TOOLWINDOW.0) & !WS_EX_APPWINDOW.0 & !WS_EX_TOPMOST.0
}

unsafe extern "system" fn on_change(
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
    match_scale();
    look_at_moved();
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

/// Every message about the screens starts the wait again.
fn wait_for_screens() {
    unsafe {
        if SETTLING.get() != 0 {
            let _ = KillTimer(None, SETTLING.get());
        }
        SETTLING.set(SetTimer(None, 0, SETTLE_MS, Some(on_settled)));
    }
}

unsafe extern "system" fn on_settled(_: HWND, _: u32, id: usize, _: u32) {
    if being_dragged() {
        return;
    }
    let _ = KillTimer(None, id);
    if SETTLING.get() == id {
        SETTLING.set(0);
    }
    log("the screens changed");
    if let Some((app, told)) = APP.get() {
        (told.screens_changed)(app);
    }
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

/// Tells the rest of the app about notes that were moved a while ago, for example with the
/// keys that send a window to another screen.
fn look_at_moved() {
    let is_quiet = SETTLING.get() == 0 && !being_dragged();
    let due = MOVED.with_borrow_mut(|moved| {
        for (_, checks) in moved.iter_mut() {
            *checks = if is_quiet { *checks + 1 } else { 0 };
        }
        moved
            .extract_if(.., |(_, checks)| *checks >= QUIET_CHECKS)
            .collect::<Vec<_>>()
    });
    for (note, _) in due {
        if let Some((window, told)) = note_window(note) {
            (told.moved_otherwise)(&window);
        }
    }
}

/// Makes notes follow a change to the display scale.
///
/// Windows tells ordinary windows about it straight away, but tells a note only once
/// it moves. So a note with the wrong scale is moved by one pixel and back.
fn match_scale() {
    if being_dragged() {
        return;
    }
    for note in NOTES.with_borrow(Vec::clone) {
        let (mut dpi, mut same) = (0, 0);
        let known = unsafe {
            IsWindowVisible(note).as_bool()
                && GetDpiForMonitor(screen(note), MDT_EFFECTIVE_DPI, &mut dpi, &mut same).is_ok()
        };
        if !known {
            continue;
        }
        let old = unsafe { GetDpiForWindow(note) };
        // Once for each change, in case it does not help.
        let tried = RESCALED.with_borrow_mut(|r| {
            let tried = r.contains(&(note, dpi));
            r.retain(|(h, _)| *h != note);
            if old != dpi {
                r.push((note, dpi));
            }
            tried
        });
        if old == dpi || tried {
            continue;
        }
        let (before, inside) = (rect(note), inner_size(note).unwrap_or_default());
        rescale(note, old, dpi);
        if let (Some(before), Some((window, told))) = (before, note_window(note)) {
            let was = Before {
                at: (before.0, before.1),
                // Only the sum of two opposite sides matters here.
                edge: Border {
                    right: before.2 - inside.0,
                    bottom: before.3 - inside.1,
                    ..Border::default()
                },
                scale: f64::from(old) / 96.0,
            };
            (told.rescaled)(&window, was);
        }
        log(&format!("display scale changed from {old} to {dpi}"));
    }
}

fn rescale(note: HWND, old: u32, dpi: u32) {
    let (Some(before), Some(inside)) = (rect(note), inner_size(note)) else {
        return;
    };
    let set = |(x, y): (i32, i32), size: Option<(i32, i32)>| {
        let mut flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER;
        if size.is_none() {
            flags |= SWP_NOSIZE;
        }
        let (width, height) = size.unwrap_or_default();
        let _ = unsafe { SetWindowPos(note, None, x, y, width, height, flags) };
    };
    set((before.0 + 1, before.1), None);
    set((before.0, before.1), None);
    if unsafe { GetDpiForWindow(note) } != dpi {
        return;
    }
    // Windows does not resize a window that is being moved by a program. The invisible
    // border around a note has its own size at each scale, so it is measured again.
    let (Some(after), Some(now)) = (rect(note), inner_size(note)) else {
        return;
    };
    let scaled = |v: i32| (f64::from(v) * f64::from(dpi) / f64::from(old)).round() as i32;
    let size = (
        scaled(inside.0) + after.2 - now.0,
        scaled(inside.1) + after.3 - now.1,
    );
    set(
        after_scaling(before, size, work_area(screen(note))),
        Some(size),
    );
}

fn inner_size(hwnd: HWND) -> Option<(i32, i32)> {
    let mut r = RECT::default();
    unsafe { GetClientRect(hwnd, &mut r) }.ok()?;
    Some((r.right, r.bottom))
}

fn being_dragged() -> bool {
    let mut info = GUITHREADINFO {
        cbSize: size_of::<GUITHREADINFO>() as u32,
        ..Default::default()
    };
    unsafe { GetGUIThreadInfo(GetCurrentThreadId(), &mut info) }.is_ok()
        && info.flags.contains(GUI_INMOVESIZE)
}

fn rect(hwnd: HWND) -> Option<Rect> {
    let mut r = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut r) }.ok()?;
    Some(sides(r))
}

fn sides(r: RECT) -> Rect {
    (r.left, r.top, r.right - r.left, r.bottom - r.top)
}

fn screen(hwnd: HWND) -> HMONITOR {
    unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) }
}

/// The part of a screen that the taskbar does not cover.
fn work_area(screen: HMONITOR) -> Rect {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let _ = unsafe { GetMonitorInfoW(screen, &mut info) };
    sides(info.rcWork)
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

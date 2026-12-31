//! Shows picked notes on a phone, through a folder that another program keeps in the cloud.
//!
//! Stickybase itself stays offline. It writes a copy of the picked notes to the folder and looks
//! there for ticks. All of that happens on one thread, which sleeps while this is turned off.
//! A tick goes to the note's own window, like one from "Find or add".

mod copy;
mod ticks;

use crate::{
    clock,
    find::{self, At, Change, Problem},
    notes::Note,
    state::App,
};
use copy::Content;
use serde::Serialize;
use std::{
    collections::{HashMap, HashSet},
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
    sync::{
        mpsc::{channel, RecvTimeoutError, Sender},
        Mutex, MutexGuard, PoisonError,
    },
    thread,
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};
use ticks::Tick;

const LOOK_EVERY: Duration = Duration::from_secs(3);
/// How often to try a file that can't be read, which is about 5 minutes in all.
const TICK_TRIES: u32 = 100;
/// Google Drive can have the copy open for a moment. Only after this many is it worth saying.
const WRITE_TRIES: u32 = 3;

/// How it is going, for the Settings page. The names match `PhoneState` in src/phone.ts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Health {
    /// Turned off, or it has not looked yet.
    #[default]
    Waiting,
    NoFolder,
    /// The folder is not there now.
    Missing,
    /// The copy can't be written.
    Refused,
    Fine,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Status {
    health: Health,
    /// When the copy was made, in seconds since 1970.
    copied_at: Option<i64>,
    left_out: usize,
}

pub struct Phone {
    wake: Sender<()>,
    status: Mutex<Status>,
    /// Held while the copy is written or removed, so that neither happens during the other.
    copy: Mutex<()>,
}

impl Phone {
    fn hold_copy(&self) -> MutexGuard<'_, ()> {
        self.copy.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn status(&self) -> MutexGuard<'_, Status> {
        self.status.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub fn start(app: &AppHandle) {
    let (wake, woken) = channel();
    app.manage(Phone {
        wake,
        status: Mutex::default(),
        copy: Mutex::default(),
    });
    let app = app.clone();
    thread::spawn(move || {
        let mut work = Work::default();
        loop {
            let (status, look_again) = work.round(&app);
            let changed = {
                let phone = app.state::<Phone>();
                let mut now = phone.status();
                let changed = *now != status;
                *now = status;
                changed
            };
            if changed {
                let _ = app.emit_to("info", "phone", ());
            }
            let ended = if look_again {
                woken.recv_timeout(LOOK_EVERY) == Err(RecvTimeoutError::Disconnected)
            } else {
                woken.recv().is_err()
            };
            if ended {
                break;
            }
        }
    });
}

/// What the thread remembers about the folder.
#[derive(Default)]
struct Work {
    folder: PathBuf,
    /// What was there last time, to wait until nobody is changing it any more.
    seen: Option<Content>,
    written: Option<Content>,
    written_at: Option<i64>,
    write_failures: u32,
    /// Files that can't be read, and how often that was tried.
    unreadable: HashMap<OsString, u32>,
    /// Files that are finished with. One that could not be removed must not count twice.
    finished: HashSet<OsString>,
}

impl Work {
    /// Returns false when there is nothing to do until someone changes a setting.
    fn round(&mut self, app: &AppHandle) -> (Status, bool) {
        let state = app.state::<App>();
        // Without the notes, the copy would become empty.
        if state.lock().blocked {
            return (Status::default(), false);
        }
        let phone = state.lock().board.phone.clone();
        if !phone.on {
            *self = Self::default();
            return (Status::default(), false);
        }
        let Some(folder) = phone.folder.clone().map(PathBuf::from) else {
            return (self.status(Health::NoFolder), false);
        };
        if self.folder != folder {
            *self = Self {
                folder: folder.clone(),
                ..Self::default()
            };
        }
        // It can come later than Stickybase when the computer starts. Making it would only be
        // in the way of the real one.
        if !folder.is_dir() {
            return (self.status(Health::Missing), true);
        }
        let ticked = self.take_ticks(
            |note| state.note(note).is_some_and(|note| note.on_phone),
            |note, change| tauri::async_runtime::block_on(find::ask(app, note, change)),
        );
        if ticked.is_err() {
            return (self.status(Health::Missing), true);
        }

        let content = Content::of(&picked(&state));
        if self.is_due(&content) {
            let files = app.state::<Phone>();
            let _held = files.hold_copy();
            // It can be turned off or moved by now.
            let now = state.lock().board.phone.clone();
            if !now.on || now.folder != phone.folder {
                return (self.status(Health::Waiting), true);
            }
            if !now.copied {
                state.change(|board| board.phone.copied = true);
            }
            self.write(&content, clock::now().seconds);
        }
        let health = match self.write_failures {
            WRITE_TRIES.. => Health::Refused,
            _ if self.written.is_none() => Health::Waiting,
            _ => Health::Fine,
        };
        (self.status(health), true)
    }

    fn status(&self, health: Health) -> Status {
        Status {
            health,
            copied_at: self.written_at,
            left_out: self.written.as_ref().map_or(0, |content| content.left_out),
        }
    }

    /// Whether the copy has to be written now. It waits until this is the same twice in a row.
    fn is_due(&mut self, content: &Content) -> bool {
        let is_calm = self.seen.as_ref() == Some(content);
        self.seen = Some(content.clone());
        let is_there = self.written.as_ref() == Some(content) && copy::path(&self.folder).exists();
        is_calm && !is_there
    }

    fn write(&mut self, content: &Content, now: i64) {
        // After a restart it often says the same already.
        let made_at = match self.written {
            None => copy::made_at(&self.folder, content),
            Some(_) => None,
        };
        let done = match made_at {
            Some(at) => Ok(at),
            None => copy::write(&self.folder, content, now).map(|()| now),
        };
        match done {
            Ok(at) => {
                self.written = Some(content.clone());
                self.written_at = Some(at);
                self.write_failures = 0;
            }
            Err(_) => self.write_failures += 1,
        }
    }

    /// Hands each tick in the folder to its note, and removes the file once that is settled.
    fn take_ticks(
        &mut self,
        is_picked: impl Fn(u64) -> bool,
        mut ask: impl FnMut(u64, Change) -> Result<(), Problem>,
    ) -> io::Result<()> {
        // What could not be removed earlier.
        self.finished
            .retain(|name| !is_removed(&self.folder.join(name)));
        let mut not_now = None;
        // Nobody knows what the ones are that never could be read, so they stay in the folder.
        let given_up = self.unreadable.iter().filter(|(_, n)| **n >= TICK_TRIES);
        let skip = given_up.map(|(name, _)| name).chain(&self.finished);
        let skip = skip.cloned().collect();
        for ticks::Found { name, tick } in ticks::look(&self.folder, &skip)? {
            let Some(tick) = tick else {
                let tries = self.unreadable.entry(name).or_default();
                *tries += 1;
                continue;
            };
            let Tick { note, index, text } = tick;
            // A note that is busy or silent is that for its other ticks too.
            if not_now == Some(note) {
                continue;
            }
            let answer = if is_picked(note) {
                let item = At::new(index, text);
                ask(note, Change::Tick { item, done: true })
            } else {
                Err(Problem::NoteGone)
            };
            match answer {
                Err(Problem::Busy | Problem::NoAnswer | Problem::Unsure) => not_now = Some(note),
                Ok(()) | Err(Problem::NoteGone | Problem::ItemGone | Problem::Full) => {
                    self.unreadable.remove(&name);
                    if !is_removed(&self.folder.join(&name)) {
                        self.finished.insert(name);
                    }
                }
            }
        }
        Ok(())
    }
}

fn is_removed(path: &Path) -> bool {
    match fs::remove_file(path) {
        Ok(()) => true,
        Err(error) => error.kind() == io::ErrorKind::NotFound,
    }
}

fn picked(app: &App) -> Vec<Note> {
    let inner = app.lock();
    let notes = inner.board.notes.iter();
    notes.filter(|note| note.on_phone).cloned().collect()
}

/// What the Settings page shows.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    on: bool,
    folder: Option<String>,
    /// There can be a copy in the folder. This does not look there.
    copied: bool,
    #[serde(flatten)]
    status: Status,
    notes: Vec<ViewNote>,
}

#[derive(Serialize)]
struct ViewNote {
    id: u64,
    name: String,
    picked: bool,
}

pub fn view(app: &AppHandle) -> View {
    let status = app.state::<Phone>().status().clone();
    let state = app.state::<App>();
    let inner = state.lock();
    let notes = inner.board.notes.iter().map(|note| ViewNote {
        id: note.id,
        name: note.content.name(),
        picked: note.on_phone,
    });
    let phone = inner.board.phone.clone();
    View {
        on: phone.on,
        folder: phone.folder,
        copied: phone.copied,
        status,
        notes: notes.collect(),
    }
}

#[tauri::command]
pub fn set_phone(app: State<'_, App>, phone: State<'_, Phone>, on: bool) {
    app.change(|board| board.phone.on = on);
    let _ = phone.wake.send(());
}

#[tauri::command]
pub fn set_note_on_phone(app: State<'_, App>, phone: State<'_, Phone>, note: u64, on: bool) {
    app.change(|board| board.with_note(note, |note| note.on_phone = on));
    let _ = phone.wake.send(());
}

/// Asks for a folder. Nothing changes when that is cancelled. The copy moves along.
#[tauri::command]
pub async fn choose_phone_folder(app: AppHandle, window: WebviewWindow) -> Result<(), String> {
    let failed = |error: &dyn std::fmt::Display| error.to_string();
    let now = app.state::<App>().lock().board.phone.folder.clone();
    let (tell, answer) = channel();
    let start = now.clone();
    // macOS opens it only from here.
    app.run_on_main_thread(move || {
        let mut dialog = rfd::AsyncFileDialog::new()
            .set_title("Folder for your phone")
            .set_parent(&window);
        if let Some(folder) = start {
            dialog = dialog.set_directory(folder);
        }
        let chosen = dialog.pick_folder();
        tauri::async_runtime::spawn(async move { tell.send(chosen.await) });
    })
    .map_err(|e| failed(&e))?;
    let chosen = tauri::async_runtime::spawn_blocking(move || answer.recv())
        .await
        .map_err(|e| failed(&e))?
        .map_err(|e| failed(&e))?;
    let Some(chosen) = chosen else {
        return Ok(());
    };
    let folder = chosen.path().to_str().map(str::to_owned);
    let folder = folder.ok_or("Stickybase can't use a folder with this name.")?;
    if Some(&folder) == now.as_ref() {
        return Ok(());
    }
    in_background(app, move |app| move_to(app, folder)).await
}

fn move_to(app: &AppHandle, folder: String) -> Result<(), String> {
    let (state, phone) = (app.state::<App>(), app.state::<Phone>());
    let before = {
        let _held = phone.hold_copy();
        state.change(|board| {
            let before = board.phone.clone();
            board.phone.folder = Some(folder);
            board.phone.copied = false;
            before
        })
    };
    let _ = phone.wake.send(());
    match before.folder.filter(|_| before.copied) {
        Some(old) => copy::remove(Path::new(&old)).map_err(|_| {
            let old = copy::path(Path::new(&old));
            format!(
                "The old copy could not be removed. You can delete it yourself: {}",
                old.display()
            )
        }),
        None => Ok(()),
    }
}

/// Removes the copy after this was turned off.
#[tauri::command]
pub async fn remove_phone_copy(app: AppHandle) -> Result<(), String> {
    in_background(app, |app| {
        let (state, phone) = (app.state::<App>(), app.state::<Phone>());
        let _held = phone.hold_copy();
        let now = state.lock().board.phone.clone();
        let folder = now.folder.filter(|_| !now.on);
        let folder = folder.ok_or("The copy is still in use.")?;
        copy::remove(Path::new(&folder))
            .map_err(|_| "The copy could not be removed. Its folder may not be there now.")?;
        state.change(|board| board.phone.copied = false);
        Ok(())
    })
    .await
}

/// A folder of another program can take long to answer.
async fn in_background(
    app: AppHandle,
    work: impl FnOnce(&AppHandle) -> Result<(), String> + Send + 'static,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || work(&app))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::Board;
    use std::cell::RefCell;

    fn work(folder: &Path) -> Work {
        Work {
            folder: folder.into(),
            ..Work::default()
        }
    }

    fn put(folder: &Path, name: &str, text: &str) -> PathBuf {
        let path = folder.join(format!("stickybase-tick-{name}.txt"));
        fs::write(&path, text).unwrap();
        path
    }

    fn milk(note: u64, index: usize) -> String {
        format!(r#"{{"note":{note},"index":{index},"text":"Milk"}}"#)
    }

    #[test]
    fn a_tick_goes_to_its_note_once_and_its_file_goes() {
        let dir = tempfile::tempdir().unwrap();
        let file = put(dir.path(), "a", &milk(3, 1));
        let asked = RefCell::new(Vec::new());
        let ask = |note, change| {
            asked.borrow_mut().push((note, change));
            Ok(())
        };
        let mut work = work(dir.path());
        work.take_ticks(|_| true, ask).unwrap();
        work.take_ticks(|_| true, ask).unwrap();
        let item = At::new(1, "Milk".into());
        assert_eq!(*asked.borrow(), [(3, Change::Tick { item, done: true })]);
        assert!(!file.exists());
    }

    #[test]
    fn what_happens_to_the_file_depends_on_the_answer() {
        for (answer, stays) in [
            (Problem::NoteGone, false),
            (Problem::ItemGone, false),
            (Problem::Busy, true),
            (Problem::NoAnswer, true),
            (Problem::Unsure, true),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let file = put(dir.path(), "a", &milk(3, 1));
            let mut work = work(dir.path());
            work.take_ticks(|_| true, |_, _| Err(answer)).unwrap();
            assert_eq!(file.exists(), stays, "{answer:?}");
            work.take_ticks(|_| true, |_, _| Ok(())).unwrap();
            assert!(!file.exists(), "{answer:?}");
        }
    }

    #[test]
    fn a_note_that_is_not_picked_is_never_asked() {
        let dir = tempfile::tempdir().unwrap();
        let file = put(dir.path(), "a", &milk(3, 1));
        let ask = |_, _| panic!("it was asked");
        work(dir.path()).take_ticks(|note| note != 3, ask).unwrap();
        assert!(!file.exists());
    }

    #[test]
    fn a_busy_note_holds_up_only_its_own_ticks() {
        let dir = tempfile::tempdir().unwrap();
        for (name, note, index) in [("a", 1, 0), ("b", 1, 1), ("c", 2, 0)] {
            put(dir.path(), name, &milk(note, index));
        }
        let mut asked = Vec::new();
        let ask = |note, _| {
            asked.push(note);
            if note == 1 {
                Err(Problem::Busy)
            } else {
                Ok(())
            }
        };
        work(dir.path()).take_ticks(|_| true, ask).unwrap();
        assert_eq!(asked, [1, 2]);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    }

    #[test]
    fn a_file_that_can_not_be_read_is_tried_for_a_while_and_then_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        let (late, broken) = (put(dir.path(), "late", ""), put(dir.path(), "broken", "{"));
        let mut work = work(dir.path());
        work.take_ticks(|_| true, |_, _| panic!()).unwrap();
        fs::write(&late, milk(3, 0)).unwrap();
        work.take_ticks(|_| true, |_, _| Ok(())).unwrap();
        assert!(!late.exists());
        for _ in 0..TICK_TRIES {
            work.take_ticks(|_| true, |_, _| panic!()).unwrap();
        }
        fs::write(&broken, milk(3, 0)).unwrap();
        work.take_ticks(|_| true, |_, _| panic!()).unwrap();
        assert!(broken.exists());
    }

    fn content(title: &str) -> Content {
        let mut note = Board::default().add(None);
        note.content.title = title.into();
        Content::of(&[note])
    }

    #[test]
    fn the_copy_waits_until_nothing_changes_and_is_written_only_then() {
        let dir = tempfile::tempdir().unwrap();
        let (one, two) = (content("One"), content("Two"));
        let mut work = work(dir.path());
        assert!(!work.is_due(&one));
        assert!(!work.is_due(&two), "still typing");
        assert!(work.is_due(&two));
        work.write(&two, 5);
        assert!(!work.is_due(&two));
        // Someone removed it.
        fs::remove_file(copy::path(dir.path())).unwrap();
        assert!(work.is_due(&two));
    }

    #[test]
    fn a_restart_does_not_write_the_same_again() {
        let dir = tempfile::tempdir().unwrap();
        work(dir.path()).write(&content("One"), 5);
        let mut again = work(dir.path());
        again.write(&content("One"), 9);
        assert_eq!(again.written_at, Some(5));
        again.write(&content("Two"), 9);
        assert_eq!(again.written_at, Some(9));
    }

    #[test]
    fn a_folder_that_is_not_there_is_never_made() {
        let dir = tempfile::tempdir().unwrap();
        let gone = dir.path().join("gone");
        let mut work = work(&gone);
        assert!(work.take_ticks(|_| true, |_, _| Ok(())).is_err());
        work.write(&content("One"), 5);
        assert!(!gone.exists() && work.written.is_none());
        assert_eq!(work.write_failures, 1);
    }
}

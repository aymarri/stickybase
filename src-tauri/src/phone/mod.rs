//! Shows picked notes on a phone, through a folder that another program keeps in the cloud.
//!
//! Stickybase itself stays offline. It writes a copy of the picked notes to the folder and looks
//! there for what the phone asks: ticks, new items and items to delete. All of that happens on one
//! thread, which sleeps while this is turned off. Each one goes to the note's own window, like
//! something from "Find or add".

mod asks;
mod copy;

use crate::{
    clock,
    find::{self, Change, Problem},
    notes::Note,
    state::App,
};
use asks::Ask;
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

const LOOK_EVERY: Duration = Duration::from_secs(3);
/// How often to try a file that can't be read, which is about 5 minutes in all.
const ASK_TRIES: u32 = 100;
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
        let notes = InApp { app, state: &state };
        if self.take_asks(&notes).is_err() {
            return (self.status(Health::Missing), true);
        }

        let (picked, settled) = for_phone(&state);
        let content = Content::of(&picked, &settled);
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

    /// Hands everything in the folder to its note, and removes each file once that is settled.
    fn take_asks(&mut self, notes: &impl Notes) -> io::Result<()> {
        // What could not be removed earlier.
        self.finished
            .retain(|name| !is_removed(&self.folder.join(name)));
        let mut not_now = None;
        // Nobody knows what the ones are that never could be read, so they stay in the folder.
        let given_up = self.unreadable.iter().filter(|(_, n)| **n >= ASK_TRIES);
        let skip = given_up.map(|(name, _)| name).chain(&self.finished);
        let skip = skip.cloned().collect();
        for asks::Found { name, ask } in asks::look(&self.folder, &skip)? {
            let Some(Ask { note, change }) = ask else {
                let tries = self.unreadable.entry(name).or_default();
                *tries += 1;
                continue;
            };
            // A note that is busy or silent is that for everything else too.
            if not_now == Some(note) {
                continue;
            }
            let id = change.id().map(str::to_owned);
            let has_number = id.is_some();
            let answer = if id.as_deref().is_some_and(|id| notes.is_settled(id)) {
                Ok(())
            } else if notes.is_picked(note) {
                notes.ask(note, change)
            } else {
                Err(Problem::NoteGone)
            };
            match answer {
                Err(Problem::Busy | Problem::NoAnswer | Problem::Unsure) => not_now = Some(note),
                // What someone wrote must not get lost, so it waits until there is room.
                Err(Problem::Full) => {}
                Ok(()) | Err(Problem::NoteGone | Problem::ItemGone) => {
                    if let Some(id) = id.filter(|id| !notes.is_settled(id)) {
                        notes.settle(&id);
                    }
                    self.unreadable.remove(&name);
                    // Until it is on the disk, the file is all there is after a power cut. The
                    // next look removes it, and knows by the number that it was done.
                    if has_number && !notes.is_saved() {
                        continue;
                    }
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

/// The picked notes, and what is settled.
fn for_phone(app: &App) -> (Vec<Note>, Vec<String>) {
    let inner = app.lock();
    let notes = inner.board.notes.iter();
    let picked = notes.filter(|note| note.on_phone).cloned().collect();
    (picked, inner.board.settled.clone())
}

/// What the files in the folder are about.
trait Notes {
    fn is_picked(&self, note: u64) -> bool;
    fn is_settled(&self, id: &str) -> bool;
    fn settle(&self, id: &str);
    /// Whether everything so far is on the disk.
    fn is_saved(&self) -> bool;
    fn ask(&self, note: u64, change: Change) -> Result<(), Problem>;
}

struct InApp<'a> {
    app: &'a AppHandle,
    state: &'a App,
}

impl Notes for InApp<'_> {
    fn is_picked(&self, note: u64) -> bool {
        self.state.note(note).is_some_and(|note| note.on_phone)
    }

    fn is_settled(&self, id: &str) -> bool {
        self.state.lock().board.settled.iter().any(|old| old == id)
    }

    fn settle(&self, id: &str) {
        self.state.change(|board| board.settle([id.to_owned()]));
    }

    fn is_saved(&self) -> bool {
        self.state.lock().is_saved()
    }

    fn ask(&self, note: u64, change: Change) -> Result<(), Problem> {
        tauri::async_runtime::block_on(find::ask(self.app, note, change))
    }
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
    use crate::{find::At, notes::Board};
    use std::cell::{Cell, RefCell};

    fn work(folder: &Path) -> Work {
        Work {
            folder: folder.into(),
            ..Work::default()
        }
    }

    /// Notes that remember what they were asked, and what is settled.
    struct Fake {
        answer: Box<dyn Fn(u64) -> Result<(), Problem>>,
        picked: fn(u64) -> bool,
        asked: RefCell<Vec<(u64, Change)>>,
        board: RefCell<Board>,
        saved: Cell<bool>,
    }

    impl Notes for Fake {
        fn is_picked(&self, note: u64) -> bool {
            (self.picked)(note)
        }

        fn is_settled(&self, id: &str) -> bool {
            self.board.borrow().settled.iter().any(|old| old == id)
        }

        fn settle(&self, id: &str) {
            self.board.borrow_mut().settle([id.to_owned()]);
        }

        fn is_saved(&self) -> bool {
            self.saved.get()
        }

        fn ask(&self, note: u64, change: Change) -> Result<(), Problem> {
            self.asked.borrow_mut().push((note, change));
            (self.answer)(note)
        }
    }

    impl Fake {
        fn new(answer: impl Fn(u64) -> Result<(), Problem> + 'static) -> Self {
            Self {
                answer: Box::new(answer),
                picked: |_| true,
                asked: RefCell::default(),
                board: RefCell::default(),
                saved: Cell::new(true),
            }
        }

        fn fine() -> Self {
            Self::new(|_| Ok(()))
        }

        fn times(&self) -> usize {
            self.asked.borrow().len()
        }
    }

    fn put(folder: &Path, name: &str, text: &str) -> PathBuf {
        let path = folder.join(format!("stickybase-{name}.txt"));
        fs::write(&path, text).unwrap();
        path
    }

    fn milk(note: u64, index: usize) -> String {
        format!(r#"{{"note":{note},"index":{index},"text":"Milk"}}"#)
    }

    /// Works for an item to add and for one to delete.
    fn milk_once(note: u64, id: &str) -> String {
        format!(r#"{{"id":"{id}","note":{note},"index":1,"text":"Milk","done":false}}"#)
    }

    const ONCE: [&str; 2] = ["add-a", "delete-a"];

    #[test]
    fn everything_goes_to_its_note_once_and_its_file_goes() {
        let item = || At::new(1, "Milk".into());
        let (id, text, done) = (|| "7-1".to_owned(), "Milk".to_owned(), true);
        for (name, text, change) in [
            ("tick-a", milk(3, 1), Change::Tick { item: item(), done }),
            (
                "add-a",
                milk_once(3, "7-1"),
                Change::Add {
                    text,
                    id: Some(id()),
                },
            ),
            (
                "delete-a",
                milk_once(3, "7-1"),
                Change::Delete {
                    item: item(),
                    done: false,
                    id: id(),
                },
            ),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let file = put(dir.path(), name, &text);
            let (notes, mut work) = (Fake::fine(), work(dir.path()));
            work.take_asks(&notes).unwrap();
            work.take_asks(&notes).unwrap();
            assert_eq!(*notes.asked.borrow(), [(3, change)]);
            assert!(!file.exists());
        }
    }

    #[test]
    fn what_happens_to_the_file_depends_on_the_answer() {
        for (answer, stays) in [
            (Problem::NoteGone, false),
            (Problem::ItemGone, false),
            (Problem::Full, true),
            (Problem::Busy, true),
            (Problem::NoAnswer, true),
            (Problem::Unsure, true),
        ] {
            for name in ["tick-a", "add-a", "delete-a"] {
                let dir = tempfile::tempdir().unwrap();
                let file = put(dir.path(), name, &milk_once(3, "7-1"));
                let mut work = work(dir.path());
                let notes = Fake::new(move |_| Err(answer));
                work.take_asks(&notes).unwrap();
                assert_eq!(file.exists(), stays, "{name} {answer:?}");
                // A phone has to hear that this will never happen, but not while it still can.
                let is_settled = notes.is_settled("7-1");
                assert_eq!(is_settled, !stays && name != "tick-a", "{name} {answer:?}");
                work.take_asks(&Fake::fine()).unwrap();
                assert!(!file.exists(), "{name} {answer:?}");
            }
        }
    }

    #[test]
    fn the_same_file_again_does_nothing_also_after_a_restart() {
        for name in ONCE {
            let dir = tempfile::tempdir().unwrap();
            let notes = Fake::fine();
            put(dir.path(), name, &milk_once(3, "7-1"));
            // Google Drive can make a second one of the same file.
            put(dir.path(), &format!("{name} (1)"), &milk_once(3, "7-1"));
            let mut first = work(dir.path());
            first.take_asks(&notes).unwrap();
            put(dir.path(), name, &milk_once(3, "7-1"));
            first.take_asks(&notes).unwrap();
            assert_eq!(notes.times(), 1, "{name}");

            // Everything that is only in memory is gone after a restart.
            let saved = serde_json::to_string(&*notes.board.borrow()).unwrap();
            let again = Fake {
                board: RefCell::new(serde_json::from_str(&saved).unwrap()),
                ..Fake::fine()
            };
            let file = put(dir.path(), name, &milk_once(3, "7-1"));
            work(dir.path()).take_asks(&again).unwrap();
            assert_eq!(again.times(), 0, "{name}");
            assert!(!file.exists());
            // Another one with the same text is something new.
            put(dir.path(), name, &milk_once(3, "7-2"));
            work(dir.path()).take_asks(&again).unwrap();
            assert_eq!(again.times(), 1, "{name}");
        }
    }

    #[test]
    fn a_note_that_did_it_after_all_is_not_asked_again() {
        for name in ONCE {
            let dir = tempfile::tempdir().unwrap();
            let file = put(dir.path(), name, &milk_once(3, "7-1"));
            let notes = Fake::new(|_| Err(Problem::Unsure));
            let mut work = work(dir.path());
            work.take_asks(&notes).unwrap();
            assert!(file.exists());
            // The note was slow. It sends the number along when it saves.
            notes.settle("7-1");
            work.take_asks(&notes).unwrap();
            assert_eq!(notes.times(), 1, "{name}");
            assert!(!file.exists());
        }
    }

    #[test]
    fn the_file_stays_until_what_it_asked_for_is_on_the_disk() {
        for name in ONCE {
            let dir = tempfile::tempdir().unwrap();
            let file = put(dir.path(), name, &milk_once(3, "7-1"));
            let notes = Fake::fine();
            notes.saved.set(false);
            let mut before = work(dir.path());
            before.take_asks(&notes).unwrap();
            before.take_asks(&notes).unwrap();
            assert_eq!(notes.times(), 1, "{name}");
            assert!(file.exists());

            // The power went out. The notes know nothing of it, so it is done after all.
            let after = Fake::fine();
            work(dir.path()).take_asks(&after).unwrap();
            assert_eq!(after.times(), 1, "{name}");
            assert!(!file.exists());

            let file = put(dir.path(), name, &milk_once(3, "7-1"));
            notes.saved.set(true);
            before.take_asks(&notes).unwrap();
            assert_eq!(notes.times(), 1, "{name}");
            assert!(!file.exists());
        }
    }

    #[test]
    fn a_note_that_is_not_picked_is_never_asked() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["tick-a", "add-a", "delete-a"] {
            put(dir.path(), name, &milk_once(3, "7-1"));
        }
        let notes = Fake {
            picked: |note| note != 3,
            ..Fake::new(|_| panic!("it was asked"))
        };
        work(dir.path()).take_asks(&notes).unwrap();
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn a_busy_note_holds_up_only_what_is_for_itself() {
        let dir = tempfile::tempdir().unwrap();
        for (name, note, index) in [("a", 1, 0), ("b", 1, 1), ("c", 2, 0)] {
            put(dir.path(), &format!("tick-{name}"), &milk(note, index));
        }
        put(dir.path(), "add-a", &milk_once(1, "7-1"));
        let answer = |note| {
            if note == 1 {
                Err(Problem::Busy)
            } else {
                Ok(())
            }
        };
        let notes = Fake::new(answer);
        work(dir.path()).take_asks(&notes).unwrap();
        let asked: Vec<_> = notes.asked.borrow().iter().map(|(note, _)| *note).collect();
        assert_eq!(asked, [1, 2]);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 3);
    }

    #[test]
    fn a_new_item_waits_for_room_on_a_full_note_and_nothing_waits_for_it() {
        let dir = tempfile::tempdir().unwrap();
        for id in ["7-1", "7-2"] {
            put(dir.path(), &format!("add-{id}"), &milk_once(3, id));
        }
        let notes = Fake::new(|_| Err(Problem::Full));
        let mut work = work(dir.path());
        work.take_asks(&notes).unwrap();
        assert_eq!(notes.times(), 2);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
        let roomy = Fake::fine();
        work.take_asks(&roomy).unwrap();
        assert_eq!(roomy.times(), 2);
    }

    #[test]
    fn a_file_that_can_not_be_read_is_tried_for_a_while_and_then_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["tick", "add", "delete"] {
            let late = put(dir.path(), &format!("{name}-late"), "");
            let broken = put(dir.path(), &format!("{name}-broken"), "{");
            let mut work = work(dir.path());
            let nobody = Fake::new(|_| panic!("it was asked"));
            work.take_asks(&nobody).unwrap();
            fs::write(&late, milk_once(3, "7-1")).unwrap();
            work.take_asks(&Fake::fine()).unwrap();
            assert!(!late.exists());
            for _ in 0..ASK_TRIES {
                work.take_asks(&nobody).unwrap();
            }
            fs::write(&broken, milk_once(3, "7-2")).unwrap();
            work.take_asks(&nobody).unwrap();
            assert!(broken.exists());
            fs::remove_file(broken).unwrap();
        }
    }

    fn content(title: &str) -> Content {
        let mut note = Board::default().add(None);
        note.content.title = title.into();
        Content::of(&[note], &[])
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
        assert!(work.take_asks(&Fake::fine()).is_err());
        work.write(&content("One"), 5);
        assert!(!gone.exists() && work.written.is_none());
        assert_eq!(work.write_failures, 1);
    }
}

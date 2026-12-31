//! The notes in memory, and saving them shortly after each change.

use crate::{
    clock,
    notes::{Board, Note},
    storage::{Copy, LoadError, Loaded, Storage},
};
use std::{
    collections::HashSet,
    path::PathBuf,
    sync::{
        mpsc::{channel, RecvTimeoutError, Sender},
        Mutex, MutexGuard, PoisonError,
    },
    thread,
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager};

const SAVE_DELAY: Duration = Duration::from_millis(300);
/// How often to try a save that something else waits for, and how long in between. This is a
/// second in all, and no note can save meanwhile.
const SAVE_TRIES: u32 = 6;
const SAVE_PAUSE: Duration = Duration::from_millis(200);
/// How often to look for deleted notes that are old enough to forget.
const TIDY_EVERY: Duration = Duration::from_secs(60 * 60);

pub struct App {
    inner: Mutex<Inner>,
    changed: Sender<()>,
    folder: PathBuf,
}

pub struct Inner {
    pub board: Board,
    storage: Storage,
    unsaved: bool,
    pub first_run: bool,
    /// A message for the user about how their notes were loaded.
    pub notice: Option<String>,
    /// True when the saved notes must not be touched. Nothing can be edited then.
    pub blocked: bool,
    /// The very first note, until it has shown its tip.
    tip_for: Option<u64>,
    /// Notes whose windows are in their final position, so moves are worth saving.
    pub placed: HashSet<u64>,
    pub hidden: bool,
    /// Goes up when all notes are replaced by a copy. A note sends it along when it saves,
    /// so that typing from before that can't overwrite what came back.
    pub generation: u64,
}

impl App {
    pub fn open(folder: PathBuf, handle: AppHandle) -> Self {
        let now = clock::now();
        let mut inner = Inner::load(Storage::new(folder.clone()), &now.day);
        inner.unsaved = inner.board.forget_old(now.seconds);
        let (changed, on_change) = channel();
        if inner.unsaved {
            let _ = changed.send(());
        }
        thread::spawn(move || loop {
            match on_change.recv_timeout(TIDY_EVERY) {
                Ok(()) => {
                    thread::sleep(SAVE_DELAY);
                    while on_change.try_recv().is_ok() {}
                    handle.state::<App>().save_and_tell(&handle);
                }
                Err(RecvTimeoutError::Timeout) => {
                    if handle.state::<App>().forget_old() {
                        crate::tray::refresh(&handle);
                    }
                }
                Err(RecvTimeoutError::Disconnected) => break,
            }
        });
        Self {
            inner: Mutex::new(inner),
            changed,
            folder,
        }
    }

    pub fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn folder(&self) -> &PathBuf {
        &self.folder
    }

    /// Changes the notes and saves them soon after.
    pub fn change<T>(&self, change: impl FnOnce(&mut Board) -> T) -> T {
        let mut inner = self.lock();
        let result = change(&mut inner.board);
        inner.unsaved = true;
        drop(inner);
        let _ = self.changed.send(());
        result
    }

    pub fn first_note(&self) -> Option<Note> {
        let note = self.lock().first_note();
        if note.is_some() {
            let _ = self.changed.send(());
        }
        note
    }

    /// Like `change`, but the change can wait until something else is saved.
    pub fn change_quietly(&self, change: impl FnOnce(&mut Board)) {
        change(&mut self.lock().board);
    }

    fn forget_old(&self) -> bool {
        let now = clock::now().seconds;
        let any = self.lock().board.forget_old(now);
        if any {
            self.change(|_| ());
        }
        any
    }

    pub fn copies(&self) -> Vec<Copy> {
        self.lock().storage.copies(&clock::now().day)
    }

    /// Replaces the notes by those in a copy. The notes as they are now become a copy too.
    pub fn use_copy(&self, name: &str) -> std::io::Result<()> {
        let now = clock::now();
        let mut inner = self.lock();
        inner.must_be_open()?;
        // The copy is made from the file, so that has to have everything.
        inner.unsaved = true;
        inner.save_patiently()?;
        let copy = inner.storage.swap_for(name, &now.day, &now.time)?;
        let before = inner.board.clone();
        inner.board.take_notes_from(copy);
        inner.unsaved = true;
        if let Err(error) = inner.save_patiently() {
            inner.board = before;
            // The file can be missing now, so this keeps trying without anyone waiting for it.
            let _ = self.changed.send(());
            return Err(error);
        }
        inner.generation += 1;
        Ok(())
    }

    /// Removes deleted notes and every older file for good.
    pub fn forget_deleted(&self) -> std::io::Result<()> {
        let mut inner = self.lock();
        inner.must_be_open()?;
        inner.board.deleted.clear();
        inner.unsaved = true;
        let Inner { storage, board, .. } = &mut *inner;
        storage.forget_older(board, &clock::now().day)?;
        inner.unsaved = false;
        Ok(())
    }

    pub fn note(&self, id: u64) -> Option<Note> {
        self.lock().board.note(id).cloned()
    }

    /// Saves straight away, if anything has changed.
    pub fn save(&self) -> std::io::Result<()> {
        self.lock().save()
    }

    fn save_and_tell(&self, handle: &AppHandle) {
        let saved = self.lock().save();
        if saved.is_err() {
            // Try again until it works, for example when the disk is full.
            thread::sleep(Duration::from_secs(3));
            let _ = self.changed.send(());
        }
        let _ = handle.emit("saved", saved.is_ok());
    }
}

impl Inner {
    fn load(mut storage: Storage, day: &str) -> Self {
        let (mut first_run, mut notice, mut blocked) = (false, None, false);
        let board = match storage.load(day) {
            Ok(Loaded::Notes(board)) => board,
            Ok(Loaded::FirstRun) => {
                first_run = true;
                Board::default()
            }
            Ok(Loaded::FromBackup(board)) => {
                notice = Some("Your notes file was damaged, so the last backup was opened. The newest changes may be missing.".into());
                board
            }
            Ok(Loaded::FromCopy(board, day)) => {
                notice = Some(format!("Your notes file was damaged, so the copy from {day} was opened. Changes since then are missing. The damaged file was kept in the notes folder."));
                board
            }
            Ok(Loaded::Unreadable) => {
                notice = Some("Your notes file and its backups could not be read. The damaged files were kept in the notes folder.".into());
                Board::default()
            }
            Err(error) => {
                blocked = true;
                notice = Some(match error {
                    LoadError::TooNew => "These notes were saved by a newer version of Stickybase. Install the newest version to open them. Nothing has been changed.",
                    LoadError::Io => "Your notes file could not be opened. Another program may be using it. Quit Stickybase from its tray icon and try again. Nothing has been changed.",
                }.into());
                Board::default()
            }
        };
        Self {
            board,
            storage,
            unsaved: false,
            first_run,
            notice,
            blocked,
            tip_for: None,
            placed: HashSet::new(),
            hidden: false,
            generation: 0,
        }
    }

    /// The blank note for someone who has none because there was nothing to open. Nobody gets
    /// one who deleted all of theirs.
    fn first_note(&mut self) -> Option<Note> {
        let has_reason = self.first_run || self.notice.is_some();
        if !self.board.notes.is_empty() || !has_reason {
            return None;
        }
        let note = self.board.add(None);
        self.unsaved = true;
        self.tip_for = self.first_run.then_some(note.id);
        Some(note)
    }

    /// Whether this note shows the tip. True only once, and only for the very first note.
    pub fn take_tip(&mut self, id: u64) -> bool {
        self.tip_for.take_if(|note| *note == id).is_some()
    }

    pub fn is_saved(&self) -> bool {
        !self.unsaved
    }

    fn save(&mut self) -> std::io::Result<()> {
        if self.unsaved && !self.blocked {
            self.storage.save(&self.board, &clock::now().day)?;
            self.unsaved = false;
        }
        Ok(())
    }

    /// For when the notes have to be in the file before anything else happens. Another program,
    /// such as a virus scanner, can have the file open for a moment, and Windows then refuses.
    fn save_patiently(&mut self) -> std::io::Result<()> {
        for _ in 1..SAVE_TRIES {
            if self.save().is_ok() {
                return Ok(());
            }
            thread::sleep(SAVE_PAUSE);
        }
        self.save()
    }

    /// Nothing may be changed when the notes could not be opened.
    fn must_be_open(&self) -> std::io::Result<()> {
        if self.blocked {
            return Err(std::io::ErrorKind::PermissionDenied.into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const DAY: &str = "2027-01-09";

    /// Starts the app with this folder, and gives the note that it makes by itself.
    fn start(folder: &std::path::Path) -> (Inner, Option<Note>) {
        let mut inner = Inner::load(Storage::new(folder.into()), DAY);
        let note = inner.first_note();
        (inner, note)
    }

    #[test]
    fn only_the_very_first_note_has_the_tip_and_only_once() {
        let dir = tempfile::tempdir().unwrap();
        let (mut inner, first) = start(dir.path());
        let first = first.unwrap().id;
        let second = inner.board.add(Some(first)).id;
        assert!(!inner.take_tip(second));
        assert!(inner.take_tip(first));
        assert!(!inner.take_tip(first), "not again when it loads again");
        inner.save().unwrap();

        // After a restart or an update there is a file.
        let (mut inner, note) = start(dir.path());
        assert_eq!(note, None);
        assert!(!inner.take_tip(first));
        // Someone deletes everything, and starts again.
        inner.board.notes.clear();
        inner.unsaved = true;
        inner.save().unwrap();
        let (mut inner, note) = start(dir.path());
        assert_eq!(note, None);
        let new = inner.board.add(None).id;
        assert!(!inner.take_tip(new));
    }

    #[test]
    fn a_note_with_a_message_about_a_damaged_file_has_no_tip() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("notes.json"), "{").unwrap();
        let (mut inner, note) = start(dir.path());
        assert!(inner.notice.is_some());
        assert!(!inner.take_tip(note.unwrap().id));
    }

    fn inner(folder: &std::path::Path) -> Inner {
        let mut inner = Inner::load(Storage::new(folder.into()), DAY);
        inner.first_run = false;
        inner.board.add(None);
        inner.unsaved = true;
        inner
    }

    fn names(folder: &std::path::Path) -> Vec<String> {
        let files = fs::read_dir(folder).unwrap();
        let mut names: Vec<_> = files
            .map(|f| f.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_save_that_is_in_the_way_of_something_is_tried_again() {
        let dir = tempfile::tempdir().unwrap();
        let mut inner = inner(dir.path());
        // Stands in for a file that another program has open.
        let in_the_way = dir.path().join("notes.new.json");
        fs::create_dir(&in_the_way).unwrap();
        assert!(inner.save().is_err());
        let gone = thread::spawn(move || {
            thread::sleep(Duration::from_millis(300));
            fs::remove_dir(in_the_way).unwrap();
        });
        inner.save_patiently().unwrap();
        gone.join().unwrap();
        assert!(!inner.unsaved);
        assert_eq!(names(dir.path()), ["notes.json"]);
    }

    #[test]
    fn it_does_not_try_for_longer_than_about_a_second() {
        let dir = tempfile::tempdir().unwrap();
        let mut inner = inner(dir.path());
        fs::create_dir(dir.path().join("notes.new.json")).unwrap();
        let from = std::time::Instant::now();
        assert!(inner.save_patiently().is_err());
        let took = from.elapsed();
        assert!(took > Duration::from_millis(900) && took < Duration::from_secs(3));
        assert!(inner.unsaved);
    }

    /// The real thing: Windows refuses to swap a file that a program has open like this.
    #[cfg(windows)]
    #[test]
    fn notes_that_another_program_reads_are_saved_a_moment_later() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = tempfile::tempdir().unwrap();
        let mut inner = inner(dir.path());
        inner.save().unwrap();
        // Others may read and write, but not remove or rename.
        let main = dir.path().join("notes.json");
        let open = fs::OpenOptions::new().read(true).share_mode(3).open(main);
        let open = open.unwrap();
        inner.board.add(None);
        inner.unsaved = true;
        assert!(inner.save().is_err());
        let closed = thread::spawn(move || {
            thread::sleep(Duration::from_millis(300));
            drop(open);
        });
        inner.save_patiently().unwrap();
        closed.join().unwrap();
        assert_eq!(names(dir.path()), ["notes.backup.json", "notes.json"]);
    }
}

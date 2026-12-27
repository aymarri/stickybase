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
    /// Notes whose windows are in their final position, so moves are worth saving.
    pub placed: HashSet<u64>,
    pub hidden: bool,
    /// Goes up when all notes are replaced by a copy. A note sends it along when it saves,
    /// so that typing from before that can't overwrite what came back.
    pub generation: u64,
}

impl App {
    pub fn open(folder: PathBuf, handle: AppHandle) -> Self {
        let mut storage = Storage::new(folder.clone());
        let (mut first_run, mut notice, mut blocked) = (false, None, false);
        let now = clock::now();
        let mut board = match storage.load(&now.day) {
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
        let unsaved = board.forget_old(now.seconds);
        let (changed, on_change) = channel();
        if unsaved {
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
            inner: Mutex::new(Inner {
                board,
                storage,
                unsaved,
                first_run,
                notice,
                blocked,
                placed: HashSet::new(),
                hidden: false,
                generation: 0,
            }),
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
        inner.save()?;
        let copy = inner.storage.swap_for(name, &now.day, &now.time)?;
        let before = inner.board.clone();
        inner.board.take_notes_from(copy);
        inner.unsaved = true;
        if let Err(error) = inner.save() {
            inner.board = before;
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
    fn save(&mut self) -> std::io::Result<()> {
        if self.unsaved && !self.blocked {
            self.storage.save(&self.board, &clock::now().day)?;
            self.unsaved = false;
        }
        Ok(())
    }

    /// Nothing may be changed when the notes could not be opened.
    fn must_be_open(&self) -> std::io::Result<()> {
        if self.blocked {
            return Err(std::io::ErrorKind::PermissionDenied.into());
        }
        Ok(())
    }
}

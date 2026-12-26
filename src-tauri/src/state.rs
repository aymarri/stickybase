//! The notes in memory, and saving them shortly after each change.

use crate::{
    notes::{Board, Note},
    storage::{LoadError, Loaded, Storage},
};
use std::{
    collections::HashSet,
    path::PathBuf,
    sync::{
        mpsc::{channel, Sender},
        Mutex, MutexGuard, PoisonError,
    },
    thread,
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager};

const SAVE_DELAY: Duration = Duration::from_millis(300);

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
    pub notice: Option<&'static str>,
    /// True when the saved notes must not be touched. Nothing can be edited then.
    pub blocked: bool,
    /// Notes whose windows are in their final position, so moves are worth saving.
    pub placed: HashSet<u64>,
    pub hidden: bool,
}

impl App {
    pub fn open(folder: PathBuf, handle: AppHandle) -> Self {
        let mut storage = Storage::new(folder.clone());
        let (mut first_run, mut notice, mut blocked) = (false, None, false);
        let board = match storage.load() {
            Ok(Loaded::Notes(board)) => board,
            Ok(Loaded::FirstRun) => {
                first_run = true;
                Board::default()
            }
            Ok(Loaded::FromBackup(board)) => {
                notice = Some("Your notes file was damaged, so the last backup was opened. The newest changes may be missing.");
                board
            }
            Ok(Loaded::Unreadable) => {
                notice = Some("Your notes file and its backup could not be read. Copies were kept in the Stickybase data folder.");
                Board::default()
            }
            Err(error) => {
                blocked = true;
                notice = Some(match error {
                    LoadError::TooNew => "These notes were saved by a newer version of Stickybase. Install the newest version to open them. Nothing has been changed.",
                    LoadError::Io => "Your notes file could not be opened. Another program may be using it. Quit Stickybase from its tray icon and try again. Nothing has been changed.",
                });
                Board::default()
            }
        };
        let (changed, on_change) = channel();
        thread::spawn(move || {
            while on_change.recv().is_ok() {
                thread::sleep(SAVE_DELAY);
                while on_change.try_recv().is_ok() {}
                handle.state::<App>().save_and_tell(&handle);
            }
        });
        Self {
            inner: Mutex::new(Inner {
                board,
                storage,
                unsaved: false,
                first_run,
                notice,
                blocked,
                placed: HashSet::new(),
                hidden: false,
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
            self.storage.save(&self.board)?;
            self.unsaved = false;
        }
        Ok(())
    }
}

//! Loading, saving and backups. One JSON file holds everything.
//!
//! A save writes a new file, keeps the current one as the backup, then swaps the
//! new one in. A crash at any point leaves at least one complete file.
//!
//! Before the first change of each day, the file is also copied to the folder `backups`.

mod copies;

use crate::notes::{Board, FORMAT_VERSION};
use copies::Copies;
pub use copies::Copy;
use std::{
    fs, io,
    io::Write,
    path::{Path, PathBuf},
};

const MAIN: &str = "notes.json";
const BACKUP: &str = "notes.backup.json";
const TEMP: &str = "notes.new.json";
const DAMAGED: &str = "damaged-";

pub struct Storage {
    folder: PathBuf,
    /// Set when the file on disk could not be read, so it is never used as the backup.
    main_is_bad: bool,
    copies: Copies,
}

#[derive(Debug, PartialEq)]
pub enum Loaded {
    /// Nothing saved yet.
    FirstRun,
    Notes(Board),
    /// The main file was missing or damaged and the backup was used.
    FromBackup(Board),
    /// Neither of those could be read, so the newest daily copy was used. Holds its day.
    FromCopy(Board, String),
    /// Nothing could be read. Damaged files were set aside, not deleted.
    Unreadable,
}

#[derive(Debug)]
pub enum LoadError {
    /// Saved by a later version of Stickybase. Opening it could lose notes.
    TooNew,
    Io,
}

enum ReadError {
    Missing,
    Damaged,
    TooNew,
    Io,
}

impl Storage {
    pub fn new(folder: PathBuf) -> Self {
        Self {
            copies: Copies::new(folder.join("backups")),
            folder,
            main_is_bad: false,
        }
    }

    pub fn load(&mut self, today: &str) -> Result<Loaded, LoadError> {
        let main = read(&self.folder.join(MAIN));
        let main_missing = matches!(main, Err(ReadError::Missing));
        match main {
            Ok(board) => return Ok(Loaded::Notes(board)),
            Err(ReadError::TooNew) => return Err(LoadError::TooNew),
            Err(ReadError::Io) => return Err(LoadError::Io),
            Err(ReadError::Damaged) => {
                self.main_is_bad = true;
                self.set_aside(MAIN)?;
            }
            Err(ReadError::Missing) => {}
        }
        let backup = read(&self.folder.join(BACKUP));
        let nothing_saved = main_missing && matches!(backup, Err(ReadError::Missing));
        match backup {
            Ok(board) => return Ok(Loaded::FromBackup(board)),
            Err(ReadError::TooNew) => return Err(LoadError::TooNew),
            Err(ReadError::Io) => return Err(LoadError::Io),
            Err(ReadError::Damaged) => self.set_aside(BACKUP)?,
            Err(ReadError::Missing) => {}
        }
        Ok(match self.copies.newest(today) {
            Some((board, day)) => Loaded::FromCopy(board, day),
            None if nothing_saved => Loaded::FirstRun,
            None => Loaded::Unreadable,
        })
    }

    pub fn save(&mut self, board: &Board, today: &str) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let main = self.folder.join(MAIN);
        if !self.main_is_bad {
            self.copies.before_change(&main, today);
        }
        let temp = self.folder.join(TEMP);
        write(&temp, &serde_json::to_vec_pretty(board)?)?;
        if !self.main_is_bad && main.exists() {
            fs::rename(&main, self.folder.join(BACKUP))?;
        }
        fs::rename(&temp, &main)?;
        self.main_is_bad = false;
        Ok(())
    }

    /// The copies that can be read, newest first.
    pub fn copies(&self, today: &str) -> Vec<Copy> {
        self.copies.list(today)
    }

    /// Gives the notes in a copy, after keeping a copy of the notes as they were last saved.
    pub fn swap_for(&mut self, name: &str, day: &str, time: &str) -> io::Result<Board> {
        let board = self.copies.read(name)?;
        self.copies
            .before_going_back(&self.folder.join(MAIN), day, time)?;
        Ok(board)
    }

    /// Removes every older file, so that only what `board` holds is left.
    pub fn forget_older(&mut self, board: &Board, today: &str) -> io::Result<()> {
        self.save(board, today)?;
        // The backup is now the save before that one, which still has the older text.
        let backup = self.folder.join(BACKUP);
        let temp = self.folder.join(TEMP);
        fs::copy(self.folder.join(MAIN), &temp)?;
        fs::rename(&temp, &backup)?;
        self.copies.remove_all(today)?;
        for file in fs::read_dir(&self.folder)? {
            let file = file?;
            if file.file_name().to_string_lossy().starts_with(DAMAGED) {
                fs::remove_file(file.path())?;
            }
        }
        Ok(())
    }

    /// Keeps a copy of a damaged file under a name that is never overwritten.
    fn set_aside(&self, name: &str) -> Result<(), LoadError> {
        let from = self.folder.join(name);
        let to = (1..)
            .map(|n| self.folder.join(format!("{DAMAGED}{n}-{name}")))
            .find(|p| !p.exists())
            .expect("there is always a free number");
        fs::copy(from, to).map(drop).map_err(|_| LoadError::Io)
    }
}

fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = fs::File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

fn read(path: &Path) -> Result<Board, ReadError> {
    match fs::read(path) {
        Ok(bytes) => parse(&bytes),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Err(ReadError::Missing),
        Err(_) => Err(ReadError::Io),
    }
}

fn parse(bytes: &[u8]) -> Result<Board, ReadError> {
    #[derive(serde::Deserialize)]
    struct Version {
        version: u32,
    }
    let version: Version = serde_json::from_slice(bytes).map_err(|_| ReadError::Damaged)?;
    if version.version > FORMAT_VERSION {
        return Err(ReadError::TooNew);
    }
    serde_json::from_slice::<Board>(bytes)
        .map(Board::cleaned)
        .map_err(|_| ReadError::Damaged)
}

#[cfg(test)]
mod tests;

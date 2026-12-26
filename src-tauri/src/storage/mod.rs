//! Loading, saving and backups. One JSON file holds everything.
//!
//! A save writes a new file, keeps the current one as the backup, then swaps the
//! new one in. A crash at any point leaves at least one complete file.

use crate::notes::{Board, FORMAT_VERSION};
use std::{
    fs, io,
    io::Write,
    path::{Path, PathBuf},
};

const MAIN: &str = "notes.json";
const BACKUP: &str = "notes.backup.json";
const TEMP: &str = "notes.new.json";

pub struct Storage {
    folder: PathBuf,
    /// Set when the file on disk could not be read, so it is never used as the backup.
    main_is_bad: bool,
}

#[derive(Debug, PartialEq)]
pub enum Loaded {
    /// Nothing saved yet.
    FirstRun,
    Notes(Board),
    /// The main file was missing or damaged and the backup was used.
    FromBackup(Board),
    /// Neither file could be read. Both were set aside, not deleted.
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
            folder,
            main_is_bad: false,
        }
    }

    pub fn load(&mut self) -> Result<Loaded, LoadError> {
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
        match read(&self.folder.join(BACKUP)) {
            Ok(board) => Ok(Loaded::FromBackup(board)),
            Err(ReadError::TooNew) => Err(LoadError::TooNew),
            Err(ReadError::Io) => Err(LoadError::Io),
            Err(ReadError::Missing) if main_missing => Ok(Loaded::FirstRun),
            Err(ReadError::Missing) => Ok(Loaded::Unreadable),
            Err(ReadError::Damaged) => {
                self.set_aside(BACKUP)?;
                Ok(Loaded::Unreadable)
            }
        }
    }

    pub fn save(&mut self, board: &Board) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let (main, temp) = (self.folder.join(MAIN), self.folder.join(TEMP));
        let mut file = fs::File::create(&temp)?;
        file.write_all(&serde_json::to_vec_pretty(board)?)?;
        file.sync_all()?;
        drop(file);
        if !self.main_is_bad && main.exists() {
            fs::rename(&main, self.folder.join(BACKUP))?;
        }
        fs::rename(&temp, &main)?;
        self.main_is_bad = false;
        Ok(())
    }

    /// Keeps a copy of a damaged file under a name that is never overwritten.
    fn set_aside(&self, name: &str) -> Result<(), LoadError> {
        let from = self.folder.join(name);
        let to = (1..)
            .map(|n| self.folder.join(format!("damaged-{n}-{name}")))
            .find(|p| !p.exists())
            .expect("there is always a free number");
        fs::copy(from, to).map(drop).map_err(|_| LoadError::Io)
    }
}

fn read(path: &Path) -> Result<Board, ReadError> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(ReadError::Missing),
        Err(_) => return Err(ReadError::Io),
    };
    #[derive(serde::Deserialize)]
    struct Version {
        version: u32,
    }
    let version: Version = serde_json::from_slice(&bytes).map_err(|_| ReadError::Damaged)?;
    if version.version > FORMAT_VERSION {
        return Err(ReadError::TooNew);
    }
    serde_json::from_slice::<Board>(&bytes)
        .map(Board::cleaned)
        .map_err(|_| ReadError::Damaged)
}

#[cfg(test)]
mod tests;

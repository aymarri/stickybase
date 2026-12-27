//! Copies of the notes file from earlier days, and from just before going back to one.

use super::{parse, read, write};
use crate::notes::Board;
use serde::Serialize;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// Counts copies and not days, so that a week away does not remove them all.
const KEEP_DAILY: usize = 7;
const KEEP_BEFORE: usize = 5;
const DAILY: &str = "notes-";
const BEFORE: &str = "before-";
const TEMP: &str = "copy.new.json";

pub struct Copies {
    folder: PathBuf,
    /// The day that has been dealt with, so that this happens once a day.
    done_for: Option<String>,
}

/// What the Settings page shows about a copy.
#[derive(Debug, PartialEq, Serialize)]
pub struct Copy {
    pub name: String,
    pub day: String,
    /// Only for a copy that was made just before going back to another one.
    pub time: Option<String>,
    /// What each note in it is called.
    pub notes: Vec<String>,
}

/// The day, and the time if there is one, in the name of a copy.
fn parts(name: &str) -> Option<(&str, Option<&str>)> {
    let digits = |s: &str, len| s.len() == len && s.bytes().all(|b| b.is_ascii_digit());
    let is_day = |s: &str| {
        let mut parts = s.split('-');
        let mut next = |len| parts.next().is_some_and(|p| digits(p, len));
        next(4) && next(2) && next(2) && parts.next().is_none()
    };
    let name = name.strip_suffix(".json")?;
    if let Some(day) = name.strip_prefix(DAILY) {
        return is_day(day).then_some((day, None));
    }
    let (day, time) = name.strip_prefix(BEFORE)?.rsplit_once('-')?;
    (is_day(day) && digits(time, 6)).then_some((day, Some(time)))
}

impl Copies {
    pub fn new(folder: PathBuf) -> Self {
        Self {
            folder,
            done_for: None,
        }
    }

    /// Copies the notes file if this is the first change today. A copy that can't be made
    /// must never stop the notes from being saved, so this only tries again at the next save.
    pub fn before_change(&mut self, main: &Path, today: &str) {
        if self.done_for.as_deref() == Some(today) {
            return;
        }
        let name = format!("{DAILY}{today}.json");
        let done = !main.exists()
            || self.folder.join(&name).exists()
            || self.copy(main, &name, today, KEEP_DAILY).is_ok();
        if done {
            self.done_for = Some(today.into());
        }
    }

    pub fn before_going_back(&self, main: &Path, day: &str, time: &str) -> io::Result<()> {
        let name = format!("{BEFORE}{day}-{time}.json");
        self.copy(main, &name, day, KEEP_BEFORE)
    }

    /// Copies a file that can be read, under a temporary name first, and removes the oldest
    /// copies of the same kind.
    fn copy(&self, main: &Path, name: &str, today: &str, keep: usize) -> io::Result<()> {
        let bytes = fs::read(main)?;
        parse(&bytes).map_err(|_| io::Error::from(io::ErrorKind::InvalidData))?;
        fs::create_dir_all(&self.folder)?;
        let temp = self.folder.join(TEMP);
        let copied = write(&temp, &bytes).and_then(|()| fs::rename(&temp, self.folder.join(name)));
        if copied.is_err() {
            let _ = fs::remove_file(&temp);
            return copied;
        }
        let kind = if name.starts_with(DAILY) {
            DAILY
        } else {
            BEFORE
        };
        let mut others = self.names(today);
        others.retain(|other| other.starts_with(kind) && other != name);
        for old in others.iter().skip(keep - 1) {
            let _ = fs::remove_file(self.folder.join(old));
        }
        Ok(())
    }

    /// Names of all copies, newest first. Dates that are still to come were made while the
    /// clock was wrong, so they count as the oldest.
    fn names(&self, today: &str) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(&self.folder)
            .into_iter()
            .flatten()
            .filter_map(|file| file.ok()?.file_name().into_string().ok())
            .filter(|name| parts(name).is_some())
            .collect();
        names.sort_by(|a, b| {
            let key = |name: &str| {
                let (day, time) = parts(name).unwrap_or_default();
                // On the same day, the daily copy was made first.
                (day <= today, day.to_owned(), time.map(str::to_owned))
            };
            key(b).cmp(&key(a))
        });
        names
    }

    /// The newest daily copy that can be read, and its day.
    pub fn newest(&self, today: &str) -> Option<(Board, String)> {
        self.names(today)
            .into_iter()
            .filter(|name| name.starts_with(DAILY))
            .find_map(|name| {
                let board = read(&self.folder.join(&name)).ok()?;
                Some((board, parts(&name)?.0.to_owned()))
            })
    }

    pub fn list(&self, today: &str) -> Vec<Copy> {
        self.names(today)
            .into_iter()
            .filter_map(|name| {
                let board = self.read(&name).ok()?;
                let (day, time) = parts(&name)?;
                Some(Copy {
                    day: day.into(),
                    time: time.map(str::to_owned),
                    notes: board.notes.iter().map(|n| n.content.name()).collect(),
                    name,
                })
            })
            .collect()
    }

    pub fn read(&self, name: &str) -> io::Result<Board> {
        // Only a name that this app made, so never a path to somewhere else.
        if parts(name).is_none() {
            return Err(io::ErrorKind::NotFound.into());
        }
        read(&self.folder.join(name)).map_err(|_| io::ErrorKind::InvalidData.into())
    }

    /// Today counts as dealt with, or the next save would make a new copy straight away.
    pub fn remove_all(&mut self, today: &str) -> io::Result<()> {
        self.done_for = Some(today.into());
        for name in self.names(today) {
            fs::remove_file(self.folder.join(name))?;
        }
        let _ = fs::remove_file(self.folder.join(TEMP));
        Ok(())
    }
}

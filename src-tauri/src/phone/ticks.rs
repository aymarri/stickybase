//! Ticks that a phone left in the folder, each in its own small file.
//!
//! The name starts with `stickybase-tick-` and ends in `.txt`. What is in between doesn't matter,
//! as long as two ticks differ: `stickybase-tick-3-0-1798725909123.txt` has the note, the place
//! and the time. An item's text can't be in it, because Windows doesn't allow every character in
//! a name. The file holds JSON: `{"note":3,"index":0,"text":"Milk"}`.
//!
//! Anyone who can write in the folder can make these, so nothing in them is trusted.

use serde::Deserialize;
use std::{
    collections::HashSet,
    ffi::OsString,
    fs,
    io::{self, Read},
    path::Path,
};

const START: &str = "stickybase-tick-";
const END: &str = ".txt";
/// An item has at most 20,000 characters.
const MAX_SIZE: u64 = 150_000;
/// How many to look at in one go.
const MAX_FILES: usize = 100;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Tick {
    pub note: u64,
    pub index: usize,
    pub text: String,
}

#[derive(Debug)]
pub struct Found {
    pub name: OsString,
    /// None when the file can't be read, which can be because it is still arriving.
    pub tick: Option<Tick>,
}

/// The ticks in this folder, without those in `skip`.
pub fn look(folder: &Path, skip: &HashSet<OsString>) -> io::Result<Vec<Found>> {
    let mut found = Vec::new();
    for file in fs::read_dir(folder)? {
        let name = file?.file_name();
        let is_tick = name
            .to_str()
            .is_some_and(|name| name.starts_with(START) && name.ends_with(END));
        if !is_tick || skip.contains(&name) {
            continue;
        }
        let tick = read(&folder.join(&name));
        found.push(Found { name, tick });
        if found.len() == MAX_FILES {
            break;
        }
    }
    // From the bottom up: a ticked item can move down, and the ones above it then stay in place.
    found.sort_by_key(|found| {
        let tick = found.tick.as_ref();
        tick.map(|tick| (tick.note, std::cmp::Reverse(tick.index)))
    });
    Ok(found)
}

fn read(path: &Path) -> Option<Tick> {
    if !fs::metadata(path).ok()?.is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    let file = fs::File::open(path).ok()?;
    file.take(MAX_SIZE + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > MAX_SIZE {
        return None;
    }
    serde_json::from_slice(&bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_files_with_the_right_name_and_content_count() {
        let dir = tempfile::tempdir().unwrap();
        let put = |name: &str, text: &str| fs::write(dir.path().join(name), text).unwrap();
        let milk = r#"{"note":3,"index":0,"text":"Milk","time":"later"}"#;
        put("stickybase-tick-3-0-5.txt", milk);
        put(
            "stickybase-tick-3-4-5.txt",
            r#"{"note":3,"index":4,"text":"a/b?"}"#,
        );
        put("stickybase-tick-empty.txt", "");
        put("stickybase-tick-half.txt", &milk[..20]);
        put(
            "stickybase-tick-minus.txt",
            r#"{"note":-3,"index":0,"text":"Milk"}"#,
        );
        put(
            "stickybase-tick-big.txt",
            &format!("{milk}{}", " ".repeat(150_000)),
        );
        fs::create_dir(dir.path().join("stickybase-tick-folder.txt")).unwrap();
        put("stickybase-notes.txt", milk);
        put("my stickybase-tick-3.txt", milk);
        put("stickybase-tick-3.gdoc", milk);
        put("stickybase-tick-skipped.txt", milk);

        let skip = HashSet::from(["stickybase-tick-skipped.txt".into()]);
        let found = look(dir.path(), &skip).unwrap();
        let ticks: Vec<_> = found
            .iter()
            .filter_map(|found| found.tick.as_ref())
            .collect();
        let ticks: Vec<_> = ticks.iter().map(|t| (t.index, t.text.as_str())).collect();
        assert_eq!(ticks, [(4, "a/b?"), (0, "Milk")]);
        assert_eq!(found.len(), 7);
        assert!(look(&dir.path().join("gone"), &skip).is_err());
    }
}

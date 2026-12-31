//! What a phone asks for: small files that it left in the folder, each with one thing to do.
//!
//! The start of the name says what it is, and it ends in `.txt`. What is in between doesn't
//! matter, as long as two files differ. The text of an item can't be in it, because Windows
//! doesn't allow every character in a name. Each file holds JSON:
//!
//! | Name | Content |
//! |---|---|
//! | `stickybase-tick-….txt` | `{"note":3,"index":0,"text":"Milk"}` |
//! | `stickybase-add-….txt` | `{"id":"1798725909123-4821","note":3,"text":"Milk"}` |
//! | `stickybase-delete-….txt` | `{"id":"…","note":3,"index":0,"text":"Milk","done":false}` |
//!
//! A tick can be done twice without harm. The other two can't, so those have a number of their own.
//!
//! Anyone who can write in the folder can make these, so nothing in them is trusted.

use crate::find::{At, Change};
use serde::{de::DeserializeOwned, Deserialize};
use std::{
    cmp::Reverse,
    collections::HashSet,
    ffi::OsString,
    fs,
    io::{self, Read},
    path::Path,
};

const END: &str = ".txt";
/// An item has at most 20,000 characters.
const MAX_SIZE: u64 = 150_000;
/// How many to look at in one go.
const MAX_FILES: usize = 100;
/// Nobody writes more than this on a widget.
const MAX_ADD: usize = 1000;
const MAX_ID: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    // In the order in which they are done. A deleted item makes room for a new one.
    Tick,
    Delete,
    Add,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ask {
    pub note: u64,
    pub change: Change,
}

#[derive(Debug)]
pub struct Found {
    pub name: OsString,
    /// None when the file can't be used, which can be because it is still arriving.
    pub ask: Option<Ask>,
}

#[derive(Deserialize)]
struct Tick {
    note: u64,
    #[serde(flatten)]
    item: At,
}

#[derive(Deserialize)]
struct Delete {
    id: String,
    note: u64,
    #[serde(flatten)]
    item: At,
    #[serde(default)]
    done: bool,
}

#[derive(Deserialize)]
struct Add {
    id: String,
    note: u64,
    text: String,
}

/// What is asked for in this folder, without the files in `skip`.
pub fn look(folder: &Path, skip: &HashSet<OsString>) -> io::Result<Vec<Found>> {
    let mut found = Vec::new();
    for file in fs::read_dir(folder)? {
        let name = file?.file_name();
        let Some(kind) = name.to_str().and_then(kind_of) else {
            continue;
        };
        if skip.contains(&name) {
            continue;
        }
        let ask = read(&folder.join(&name), kind);
        found.push((kind, Found { name, ask }));
        if found.len() == MAX_FILES {
            break;
        }
    }
    found.sort_by_cached_key(|(kind, found)| {
        let ask = found.ask.as_ref()?;
        let (index, id) = match &ask.change {
            // From the bottom up: an item that moves down or goes leaves the ones above it in place.
            Change::Tick { item, .. } | Change::Delete { item, .. } => (item.index(), None),
            // A number starts with the time, so this is the order in which they were written.
            Change::Add { id, .. } => (0, id.clone()),
        };
        Some((ask.note, *kind, Reverse(index), id))
    });
    Ok(found.into_iter().map(|(_, found)| found).collect())
}

fn kind_of(name: &str) -> Option<Kind> {
    let name = name.strip_suffix(END)?.strip_prefix("stickybase-")?;
    let kinds = [
        ("tick-", Kind::Tick),
        ("delete-", Kind::Delete),
        ("add-", Kind::Add),
    ];
    let found = kinds.into_iter().find(|(start, _)| name.starts_with(start));
    found.map(|(_, kind)| kind)
}

fn read(path: &Path, kind: Kind) -> Option<Ask> {
    if !fs::metadata(path).ok()?.is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    let file = fs::File::open(path).ok()?;
    file.take(MAX_SIZE + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > MAX_SIZE {
        return None;
    }
    match kind {
        Kind::Tick => {
            let Tick { note, item } = json(&bytes)?;
            let change = Change::Tick { item, done: true };
            Some(Ask { note, change })
        }
        Kind::Delete => {
            let asked: Delete = json(&bytes)?;
            let change = Change::Delete {
                id: own_number(asked.id)?,
                item: asked.item,
                done: asked.done,
            };
            Some(Ask {
                note: asked.note,
                change,
            })
        }
        Kind::Add => {
            let asked: Add = json(&bytes)?;
            let change = Change::Add {
                id: Some(own_number(asked.id)?),
                text: one_line(&asked.text)?,
            };
            Some(Ask {
                note: asked.note,
                change,
            })
        }
    }
}

fn json<T: DeserializeOwned>(bytes: &[u8]) -> Option<T> {
    serde_json::from_slice(bytes).ok()
}

/// These are kept with the notes, so only something short and plain counts as one.
fn own_number(id: String) -> Option<String> {
    let is_plain = |c: char| c.is_ascii_alphanumeric() || c == '-';
    let is_fine = !id.is_empty() && id.len() <= MAX_ID && id.chars().all(is_plain);
    is_fine.then_some(id)
}

fn one_line(text: &str) -> Option<String> {
    let text = text.trim();
    let breaks = |c: char| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}');
    let is_fine = !text.is_empty() && !text.contains(breaks) && text.chars().count() <= MAX_ADD;
    is_fine.then(|| text.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asks(folder: &Path) -> Vec<Ask> {
        let found = look(folder, &HashSet::new()).unwrap();
        found.into_iter().filter_map(|found| found.ask).collect()
    }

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
        let ticks: Vec<_> = found.iter().filter_map(|f| f.ask.clone()).collect();
        let tick = |index, text: &str| Ask {
            note: 3,
            change: Change::Tick {
                item: At::new(index, text.into()),
                done: true,
            },
        };
        assert_eq!(ticks, [tick(4, "a/b?"), tick(0, "Milk")]);
        assert_eq!(found.len(), 7);
        assert!(look(&dir.path().join("gone"), &skip).is_err());
    }

    #[test]
    fn each_kind_is_read_and_they_come_in_a_safe_order() {
        let dir = tempfile::tempdir().unwrap();
        let put = |name: &str, text: &str| fs::write(dir.path().join(name), text).unwrap();
        // The names are the other way round on purpose.
        put(
            "stickybase-add-a.txt",
            r#"{"id":"200-1","note":3,"text":"Eggs"}"#,
        );
        put(
            "stickybase-add-b.txt",
            r#"{"id":"100-1","note":3,"text":"  Milk "}"#,
        );
        for (name, index) in [("a", 1), ("b", 6)] {
            put(
                &format!("stickybase-delete-{name}.txt"),
                &format!(r#"{{"id":"{name}","note":3,"index":{index},"text":"x\ny","done":true}}"#),
            );
        }
        put(
            "stickybase-tick-z.txt",
            r#"{"note":3,"index":2,"text":"Tea"}"#,
        );
        let add = |id: &str, text: &str| Change::Add {
            text: text.into(),
            id: Some(id.into()),
        };
        let delete = |id: &str, index| Change::Delete {
            item: At::new(index, "x\ny".into()),
            done: true,
            id: id.into(),
        };
        let tick = Change::Tick {
            item: At::new(2, "Tea".into()),
            done: true,
        };
        let changes: Vec<_> = asks(dir.path()).into_iter().map(|a| a.change).collect();
        assert_eq!(
            changes,
            [
                tick,
                delete("b", 6),
                delete("a", 1),
                add("100-1", "Milk"),
                add("200-1", "Eggs"),
            ]
        );
    }

    #[test]
    fn nothing_in_a_file_is_trusted() {
        let dir = tempfile::tempdir().unwrap();
        let long = "x".repeat(MAX_ADD + 1);
        let long_id = "1".repeat(MAX_ID + 1);
        for (i, (id, text)) in [
            ("1", ""),
            ("1", "  "),
            ("1", "two\\nlines"),
            ("1", "two\\u2028lines"),
            ("1", "a\\u0000b"),
            ("1", long.as_str()),
            ("", "Milk"),
            ("a b", "Milk"),
            ("../1", "Milk"),
            (long_id.as_str(), "Milk"),
        ]
        .into_iter()
        .enumerate()
        {
            let text = format!(r#"{{"id":"{id}","note":3,"index":0,"text":"{text}"}}"#);
            fs::write(dir.path().join(format!("stickybase-add-{i}.txt")), &text).unwrap();
            if id != "1" {
                let name = format!("stickybase-delete-{i}.txt");
                fs::write(dir.path().join(name), text).unwrap();
            }
        }
        let no_id = r#"{"note":3,"index":0,"text":"Milk"}"#;
        fs::write(dir.path().join("stickybase-add-x.txt"), no_id).unwrap();
        fs::write(dir.path().join("stickybase-delete-x.txt"), no_id).unwrap();
        assert_eq!(asks(dir.path()), []);
    }
}

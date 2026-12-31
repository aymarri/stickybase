//! The copy of the picked notes that a phone reads.
//!
//! It is a `.txt` file, because Google Drive's connector reads those, and holds one line of JSON:
//!
//! ```json
//! {"version":1,"copied":1798725909,"notes":[{"id":3,"title":"Shop","subheading":"",
//!  "colour":"#ffe27a","items":[{"index":0,"kind":"tick","text":"Milk","done":false,
//!  "due":"2027-01-09"}],"leftOut":2}],"settled":["1798725909123-4821"]}
//! ```
//!
//! `copied` is in seconds since 1970. `index` is the item's place on the note, which goes back in
//! a tick. `leftOut` is there only when not everything fitted, and `full` only when nothing can be
//! added. `settled` has the numbers of what a phone asked for last and what is settled, so that it
//! knows which of its own changes are in here. A copy without it comes from a version before
//! 1.4.5, which can't add or delete.
//!
//! The connector reads a text file as if it were Markdown. It puts a `\` before marks like `*`,
//! and nobody promises what it does with a link. So in the texts every mark is a code, such as
//! `\u002a`. That is still ordinary JSON.

use crate::notes::{Item, ItemKind, Note, MAX_ITEMS};
use serde::Serialize;
use serde_json::{
    ser::{CharEscape, Formatter, Serializer},
    Value,
};
use std::{
    fs, io,
    io::Write,
    path::{Path, PathBuf},
};

const NAME: &str = "stickybase-notes.txt";
/// A widget gets at most 256 KB at a time, and the text grows a little on the way there.
const MAX_SIZE: usize = 100_000;
/// Nobody reads more than this of a title on a phone.
const MAX_TITLE: usize = 200;
/// How many settled numbers a phone gets to see. It asks for new notes long before there are more.
const MAX_SETTLED: usize = 100;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PhoneNote<'a> {
    id: u64,
    title: String,
    subheading: String,
    colour: &'a str,
    items: Vec<PhoneItem<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    left_out: Option<usize>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    full: bool,
}

#[derive(Serialize)]
struct PhoneItem<'a> {
    index: usize,
    kind: ItemKind,
    text: &'a str,
    done: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    due: Option<&'a str>,
}

/// What belongs in the copy now.
#[derive(Debug, Clone, PartialEq)]
pub struct Content {
    /// A list in JSON.
    notes: String,
    /// Another list in JSON.
    settled: String,
    /// How many items did not fit.
    pub left_out: usize,
}

impl Content {
    pub fn of(notes: &[Note], settled: &[String]) -> Self {
        let newest = settled.len().saturating_sub(MAX_SETTLED);
        Self {
            settled: json(&settled[newest..]),
            ..Self::within(notes, MAX_SIZE)
        }
    }

    /// Finished items go first when there is too much. After that, whatever comes last.
    fn within(notes: &[Note], room: usize) -> Self {
        let mut notes: Vec<_> = notes.iter().map(PhoneNote::new).collect();
        if size(&notes) > room {
            for note in &mut notes {
                note.keep(|item| !item.done);
            }
        }
        if size(&notes) > room {
            let items: usize = notes.iter().flat_map(|note| &note.items).map(cost).sum();
            // Room for `leftOut` on each note too.
            let rest = size(&notes) - items + notes.len() * 20;
            let mut room = room.saturating_sub(rest);
            for note in &mut notes {
                note.keep(|item| {
                    let left = room.checked_sub(cost(item));
                    room = left.unwrap_or(0);
                    left.is_some()
                });
            }
        }
        Self {
            left_out: notes.iter().filter_map(|note| note.left_out).sum(),
            notes: json(&notes),
            settled: "[]".into(),
        }
    }
}

impl<'a> PhoneNote<'a> {
    fn new(note: &'a Note) -> Self {
        let content = &note.content;
        let heading = |text: &str, hidden| match hidden {
            true => String::new(),
            false => text.chars().take(MAX_TITLE).collect(),
        };
        let items = content.items.iter().enumerate();
        Self {
            id: note.id,
            title: heading(&content.title, content.hide_title),
            subheading: heading(&content.subheading, content.hide_subheading),
            colour: &content.style.background,
            items: items
                .filter(|(_, item)| !item.text.trim().is_empty())
                .map(|(index, item)| PhoneItem::new(index, item))
                .collect(),
            left_out: None,
            full: content.items.len() >= MAX_ITEMS,
        }
    }

    fn keep(&mut self, keep: impl FnMut(&PhoneItem) -> bool) {
        let before = self.items.len();
        self.items.retain(keep);
        let left_out = self.left_out.unwrap_or(0) + before - self.items.len();
        self.left_out = (left_out > 0).then_some(left_out);
    }
}

impl<'a> PhoneItem<'a> {
    fn new(index: usize, item: &'a Item) -> Self {
        Self {
            index,
            kind: item.kind,
            text: &item.text,
            done: item.done,
            due: item.due.as_deref(),
        }
    }
}

/// Writes JSON with a code for every mark in a text, and for all but the first of some spaces.
struct Coded;

impl Coded {
    fn code<W: ?Sized + Write>(writer: &mut W, letter: char) -> io::Result<()> {
        write!(writer, "\\u{:04x}", letter as u32)
    }
}

impl Formatter for Coded {
    fn write_string_fragment<W: ?Sized + Write>(
        &mut self,
        writer: &mut W,
        fragment: &str,
    ) -> io::Result<()> {
        let mut before = ' ';
        for letter in fragment.chars() {
            if letter.is_ascii_punctuation() || (letter == ' ' && before == ' ') {
                Self::code(writer, letter)?;
            } else {
                write!(writer, "{letter}")?;
            }
            before = letter;
        }
        Ok(())
    }

    fn write_char_escape<W: ?Sized + Write>(
        &mut self,
        writer: &mut W,
        escape: CharEscape,
    ) -> io::Result<()> {
        let letter = match escape {
            CharEscape::Quote => '"',
            CharEscape::ReverseSolidus => '\\',
            CharEscape::Solidus => '/',
            CharEscape::Backspace => '\u{8}',
            CharEscape::FormFeed => '\u{c}',
            CharEscape::LineFeed => '\n',
            CharEscape::CarriageReturn => '\r',
            CharEscape::Tab => '\t',
            CharEscape::AsciiControl(byte) => byte.into(),
        };
        Self::code(writer, letter)
    }
}

fn json(value: &(impl Serialize + ?Sized)) -> String {
    let mut bytes = Vec::new();
    value
        .serialize(&mut Serializer::with_formatter(&mut bytes, Coded))
        .expect("text and numbers can always be written");
    String::from_utf8(bytes).expect("only whole letters were written")
}

fn size(value: &impl Serialize) -> usize {
    json(value).len()
}

fn cost(item: &PhoneItem) -> usize {
    // And a comma.
    size(item) + 1
}

pub fn path(folder: &Path) -> PathBuf {
    folder.join(NAME)
}

/// Writes over the file that is there. A new file with the same name would be another one to
/// Google Drive, which shows a new file as empty for up to a minute. A phone that gets half a
/// file can't read it as JSON, and keeps what it had.
pub fn write(folder: &Path, content: &Content, seconds: i64) -> io::Result<()> {
    let Content { notes, settled, .. } = content;
    let text = format!(r#"{{"version":1,"copied":{seconds},"notes":{notes},"settled":{settled}}}"#);
    let mut file = fs::File::create(path(folder))?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

/// When the copy in this folder was made, if it already says the same.
pub fn made_at(folder: &Path, content: &Content) -> Option<i64> {
    let copy: Value = serde_json::from_slice(&fs::read(path(folder)).ok()?).ok()?;
    let notes: Value = serde_json::from_str(&content.notes).ok()?;
    let settled: Value = serde_json::from_str(&content.settled).ok()?;
    let is_same = copy["notes"] == notes && copy["settled"] == settled;
    is_same.then(|| copy["copied"].as_i64())?
}

/// Fine when it is already gone, but not when the whole folder is.
pub fn remove(folder: &Path) -> io::Result<()> {
    match fs::remove_file(path(folder)) {
        Err(error) if error.kind() == io::ErrorKind::NotFound && folder.is_dir() => Ok(()),
        done => done,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::Board;
    use serde_json::json;

    fn note(change: impl FnOnce(&mut crate::notes::Content)) -> Note {
        let mut note = Board::default().add(None);
        change(&mut note.content);
        note
    }

    fn item(text: &str, done: bool) -> Item {
        Item {
            kind: ItemKind::Tick,
            text: text.into(),
            done,
            due: None,
        }
    }

    fn value(content: &Content) -> Value {
        serde_json::from_str(&content.notes).unwrap()
    }

    #[test]
    fn it_has_what_a_phone_shows_and_nothing_else() {
        let note = note(|content| {
            content.title = "Shop".into();
            content.subheading = "secret".into();
            content.hide_subheading = true;
            content.items = vec![
                item("", false),
                item("Milk", true),
                Item {
                    due: Some("2027-01-09".into()),
                    ..item("Eggs", false)
                },
                Item {
                    kind: ItemKind::Text,
                    ..item("Shuts at 7", false)
                },
            ];
        });
        assert_eq!(
            value(&Content::of(&[note], &[])),
            json!([{
                "id": 1, "title": "Shop", "subheading": "", "colour": "#ffe27a",
                "items": [
                    { "index": 1, "kind": "tick", "text": "Milk", "done": true },
                    { "index": 2, "kind": "tick", "text": "Eggs", "done": false, "due": "2027-01-09" },
                    { "index": 3, "kind": "text", "text": "Shuts at 7", "done": false },
                ],
            }])
        );
        assert_eq!(value(&Content::of(&[], &[])), json!([]));
    }

    #[test]
    fn marks_are_codes_so_that_google_drive_leaves_them_alone() {
        let text =
            " *a*  b_c \\ \"d\" <e>&amp; https://x.org/#1 [f](g)\t~~h~~ caf\u{e9} \u{2615}\n";
        let note = note(|content| content.items = vec![item(text, false)]);
        let content = Content::of(&[note], &[]);
        assert_eq!(value(&content)[0]["items"][0]["text"], text);
        assert!(content.notes.contains("caf\u{e9} \u{2615}\\u000a"));
        // Outside the codes, only the marks of JSON itself are left.
        let marks = |c: char| c.is_ascii_punctuation() && !r#"\{}[]":,"#.contains(c);
        assert!(!content.notes.contains(marks), "{}", content.notes);
        assert!(!content.notes.contains("  "));
    }

    #[test]
    fn finished_items_are_the_first_to_go_when_it_is_too_big() {
        let long = "\"x\"".repeat(20);
        let note = note(|content| {
            content.items = (0..40).map(|i| item(&long, i % 2 == 0)).collect();
        });
        let notes = [note.clone(), note];
        let all = Content::of(&notes, &[]);
        assert_eq!(all.left_out, 0);
        let half = Content::within(&notes, all.notes.len() - 1);
        assert_eq!(half.left_out, 40);
        assert_eq!(value(&half)[1]["leftOut"], 20);

        let few = Content::within(&notes, 2000);
        assert!(few.notes.len() <= 2000 && few.notes.len() > 1700);
        let left: usize = (0..2)
            .map(|i| value(&few)[i]["items"].as_array().unwrap().len())
            .sum();
        assert_eq!(few.left_out, 80 - left);
        // Too small for anything still gives the notes.
        assert_eq!(Content::within(&notes, 0).left_out, 80);
    }

    #[test]
    fn it_is_written_over_and_knows_when_it_says_the_same() {
        let dir = tempfile::tempdir().unwrap();
        let (one, none) = (
            Content::of(&[note(|c| c.title = "One".into())], &[]),
            Content::of(&[], &[]),
        );
        assert_eq!(made_at(dir.path(), &one), None);
        write(dir.path(), &one, 5).unwrap();
        assert_eq!(made_at(dir.path(), &one), Some(5));
        assert_eq!(made_at(dir.path(), &none), None);
        write(dir.path(), &none, 6).unwrap();
        assert_eq!(made_at(dir.path(), &none), Some(6));
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);

        remove(dir.path()).unwrap();
        remove(dir.path()).unwrap();
        let gone = dir.path().join("gone");
        assert!(remove(&gone).is_err() && write(&gone, &one, 7).is_err());
        assert!(!gone.exists());
    }

    #[test]
    fn it_says_what_is_settled_and_which_note_is_full() {
        let dir = tempfile::tempdir().unwrap();
        let ids: Vec<String> = (0..150).map(|i| format!("5-{i}")).collect();
        let full = note(|c| c.items = vec![item("", false); MAX_ITEMS]);
        let now = Content::of(&[full, note(|_| ())], &ids);
        write(dir.path(), &now, 5).unwrap();
        let copy: Value = serde_json::from_slice(&fs::read(path(dir.path())).unwrap()).unwrap();
        assert_eq!(copy["settled"].as_array().unwrap().len(), MAX_SETTLED);
        assert_eq!(copy["settled"][99], "5-149");
        assert_eq!(copy["notes"][0]["full"], true);
        assert!(copy["notes"][1].get("full").is_none());
        assert_eq!(made_at(dir.path(), &now), Some(5));

        // Something can be settled without changing a note, and a phone has to hear that.
        let (one, other) = (Content::of(&[], &ids[..1]), Content::of(&[], &[]));
        assert_ne!(one, other);
        write(dir.path(), &one, 6).unwrap();
        assert_eq!(made_at(dir.path(), &other), None);
        // Version 1.4.0 wrote nothing about it.
        fs::write(path(dir.path()), r#"{"version":1,"copied":7,"notes":[]}"#).unwrap();
        assert_eq!(made_at(dir.path(), &other), None);
    }
}

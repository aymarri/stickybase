//! Note data and the rules for changing it. Nothing here touches files or windows.

use serde::{Deserialize, Deserializer, Serialize};
use time::{Date, Month};

pub const FORMAT_VERSION: u32 = 1;
pub const DEFAULT_WIDTH: f64 = 280.0;
pub const DEFAULT_HEIGHT: f64 = 300.0;
pub const MIN_WIDTH: f64 = 200.0;
pub const MIN_HEIGHT: f64 = 150.0;
/// Every label of a shrunk note has this size. The height is also in src/style.css.
pub const LABEL_SIZE: (f64, f64) = (200.0, 36.0);
const MAX_SIDE: f64 = 4000.0;
const MAX_DELETED: usize = 10;
/// Deleted notes are forgotten after 30 days.
const KEEP_DELETED: i64 = 30 * 24 * 60 * 60;
// Both limits are also in src/model.ts, so that a note never shows more than is saved.
pub const MAX_ITEMS: usize = 2000;
const MAX_TEXT: usize = 20_000;
/// How many settled things from a phone to remember.
const MAX_SETTLED: usize = 500;
const DEFAULT_BACKGROUND: &str = "#ffe27a";
const DEFAULT_FONT: &str = "Nunito";
/// Command instead of Ctrl on a Mac.
const DEFAULT_FIND_KEYS: &str = "CommandOrControl+Alt+KeyN";

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemKind {
    Tick,
    Text,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub kind: ItemKind,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub done: bool,
    /// The day it is due, like `2026-01-09`, without a time or a time zone. Versions before
    /// 1.1.0 did not have this.
    #[serde(
        default,
        deserialize_with = "text_or_nothing",
        skip_serializing_if = "Option::is_none"
    )]
    pub due: Option<String>,
}

/// Anything else than text becomes nothing, because one bad date must not make the whole
/// file unreadable.
fn text_or_nothing<'de, D: Deserializer<'de>>(from: D) -> Result<Option<String>, D::Error> {
    Ok(match serde_json::Value::deserialize(from)? {
        serde_json::Value::String(text) => Some(text),
        _ => None,
    })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Style {
    pub background: String,
    pub font: String,
    pub font_size: f64,
    /// How much of the background can be seen, in percent. The text never fades. Versions
    /// before 1.3.1 did not have this.
    pub solid: f64,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            background: DEFAULT_BACKGROUND.into(),
            font: DEFAULT_FONT.into(),
            font_size: 15.0,
            solid: 100.0,
        }
    }
}

/// Everything the note window itself can edit.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Content {
    pub title: String,
    pub subheading: String,
    /// Hidden headings keep their text.
    pub hide_title: bool,
    pub hide_subheading: bool,
    pub items: Vec<Item>,
    /// Ticked items move below the others.
    pub finished_last: bool,
    pub style: Style,
    pub locked: bool,
}

/// How a new note starts, when it is not made from another note.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NewNotes {
    #[serde(flatten)]
    pub style: Style,
    pub finished_last: bool,
}

/// Where a person put the note. The app can show it somewhere else for a while, for
/// example while its screen is unplugged, and that does not change this.
///
/// Position in physical pixels, size in logical pixels. Windows and macOS place
/// monitors in physical pixels, while a note should look the same size on each.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    /// Missing until the note has been placed on a screen.
    #[serde(default)]
    pub position: Option<(i32, i32)>,
    pub width: f64,
    pub height: f64,
    /// The screen it is on. Versions before 1.0.0 did not save this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screen: Option<OnScreen>,
}

/// A screen as it was when a note was put on it, in physical pixels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OnScreen {
    /// The system's own name for this screen.
    pub id: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Default for Frame {
    fn default() -> Self {
        Self {
            position: None,
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            screen: None,
        }
    }
}

/// The small label that a note becomes when someone shrinks it, and where that belongs. It is
/// apart from `Frame`, which always has the full size: versions before 1.3.1 don't know about
/// labels and open the note as it was.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Label {
    /// False while the note is open. The label then goes back to its place next time.
    pub shrunk: bool,
    pub position: (i32, i32),
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screen: Option<OnScreen>,
    /// Where the note is when it opens from this label. As long as nobody moves either of the
    /// two, each goes back to exactly its own place. None after someone moved the label.
    #[serde(default)]
    pub note_at: Option<(i32, i32)>,
}

impl Label {
    fn frame(&self) -> Frame {
        Frame {
            position: Some(self.position),
            width: LABEL_SIZE.0,
            height: LABEL_SIZE.1,
            screen: self.screen.clone(),
        }
    }
}

/// A place on a screen, in physical pixels.
pub type Spot = ((i32, i32), Option<OnScreen>);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub id: u64,
    #[serde(flatten)]
    pub content: Content,
    #[serde(default)]
    pub frame: Frame,
    #[serde(
        default,
        deserialize_with = "label_or_nothing",
        skip_serializing_if = "Option::is_none"
    )]
    pub label: Option<Label>,
    /// Someone picked it to be on their phone. Only then does it leave this computer.
    #[serde(default, rename = "onPhone", skip_serializing_if = "is_false")]
    pub on_phone: bool,
}

fn is_false(value: &bool) -> bool {
    !value
}

/// One bad label must not make the whole file unreadable. The note then opens at full size.
fn label_or_nothing<'de, D: Deserializer<'de>>(from: D) -> Result<Option<Label>, D::Error> {
    Ok(serde_json::from_value(serde_json::Value::deserialize(from)?).ok())
}

impl Note {
    pub fn is_shrunk(&self) -> bool {
        self.label.as_ref().is_some_and(|label| label.shrunk)
    }

    /// The place and size of its window: those of the label while it is shrunk.
    pub fn shown(&self) -> Frame {
        match &self.label {
            Some(label) if label.shrunk => label.frame(),
            _ => self.frame.clone(),
        }
    }

    /// Whether the label and the note each still have the place that belongs to the other.
    fn is_paired(&self) -> bool {
        let at = self.label.as_ref().and_then(|label| label.note_at);
        at.is_some() && at == self.frame.position
    }

    /// Becomes a label: in the label's own place, or where the note is when that has moved.
    pub fn shrink(&mut self, near: impl FnOnce(&Frame) -> Spot) {
        if !self.is_paired() {
            let (position, screen) = near(&self.frame);
            self.label = Some(Label {
                shrunk: true,
                position,
                screen,
                note_at: self.frame.position,
            });
        } else if let Some(label) = &mut self.label {
            label.shrunk = true;
        }
    }

    /// Opens again: in the note's own place, or where the label is when that has moved.
    pub fn unshrink(&mut self, near: impl FnOnce(&Frame) -> Spot) {
        let is_paired = self.is_paired();
        let Some(label) = &mut self.label else {
            return;
        };
        if !is_paired {
            let (position, screen) = near(&label.frame());
            self.frame.position = Some(position);
            self.frame.screen = screen;
            label.note_at = Some(position);
        }
        label.shrunk = false;
    }

    /// Takes over where its window is now. Returns false when that is where it already was.
    fn put(&mut self, now: Frame) -> bool {
        match &mut self.label {
            Some(label) if label.shrunk => {
                let Some(position) = now.position else {
                    return false;
                };
                if (label.position, &label.screen) == (position, &now.screen) {
                    return false;
                }
                (label.position, label.screen, label.note_at) = (position, now.screen, None);
            }
            _ if self.frame == now => return false,
            _ => self.frame = now,
        }
        true
    }

    /// Like `put`, for when the display scale moved the window and nobody did. The one of the
    /// two that can't be seen moves along to `other`, so that they still belong together.
    pub fn put_scaled(&mut self, now: Frame, other: Option<(i32, i32)>) {
        let (is_paired, is_shrunk) = (self.is_paired(), self.is_shrunk());
        self.put(now);
        let Some(label) = &mut self.label else {
            return;
        };
        if is_shrunk {
            self.frame.position = other.or(self.frame.position);
        } else {
            label.position = other.unwrap_or(label.position);
        }
        label.note_at = self.frame.position.filter(|_| is_paired);
    }

    /// The place of the one that can't be seen now: the note while it is shrunk, or its label.
    pub fn unseen(&self) -> Option<Frame> {
        let label = self.label.as_ref()?;
        Some(if label.shrunk {
            self.frame.clone()
        } else {
            label.frame()
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Deleted {
    #[serde(flatten)]
    pub note: Note,
    /// In seconds since 1970.
    #[serde(default)]
    pub deleted_at: i64,
}

/// Where the copy for a phone goes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Phone {
    pub on: bool,
    /// Stays when it is turned off.
    pub folder: Option<String>,
    /// There can be a copy in the folder. Kept here, so that nothing has to look there.
    pub copied: bool,
}

/// Everything in the notes file. Versions of Stickybase ignore fields they do not know,
/// so a new field with a default does not need a new `FORMAT_VERSION`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Board {
    pub version: u32,
    #[serde(default)]
    pub notes: Vec<Note>,
    /// Recently deleted notes, newest last.
    #[serde(default)]
    pub deleted: Vec<Deleted>,
    #[serde(default)]
    pub new_notes: NewNotes,
    /// The keys that open "Find or add" from any app. None when they are turned off.
    #[serde(default = "default_find_keys")]
    pub find_keys: Option<String>,
    /// The note that "Find or add" last added something to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add_to: Option<u64>,
    #[serde(default, skip_serializing_if = "Phone::is_unused")]
    pub phone: Phone,
    /// The numbers of what a phone asked for and what is settled, newest last. Its file can still
    /// be there or come back, and must not count again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settled: Vec<String>,
    /// False until start at login has been set up once, so that turning it off sticks.
    #[serde(default)]
    pub startup_configured: bool,
    /// The highest id so far, so that a new note never gets the id of one that is closing.
    #[serde(skip)]
    last_id: u64,
}

fn default_find_keys() -> Option<String> {
    Some(DEFAULT_FIND_KEYS.into())
}

impl Default for Board {
    fn default() -> Self {
        Self {
            version: FORMAT_VERSION,
            notes: Vec::new(),
            deleted: Vec::new(),
            new_notes: NewNotes::default(),
            find_keys: default_find_keys(),
            add_to: None,
            phone: Phone::default(),
            settled: Vec::new(),
            startup_configured: false,
            last_id: 0,
        }
    }
}

impl Board {
    pub fn note(&self, id: u64) -> Option<&Note> {
        self.notes.iter().find(|n| n.id == id)
    }

    fn note_mut(&mut self, id: u64) -> Option<&mut Note> {
        self.notes.iter_mut().find(|n| n.id == id)
    }

    /// Adds a blank note that looks like the note `like`, when given.
    pub fn add(&mut self, like: Option<u64>) -> Note {
        let look = match like.and_then(|id| self.note(id)) {
            Some(note) => Content {
                items: Vec::new(),
                title: String::new(),
                subheading: String::new(),
                locked: false,
                ..note.content.clone()
            },
            None => Content {
                style: self.new_notes.style.clone(),
                finished_last: self.new_notes.finished_last,
                ..Content::default()
            },
        };
        let ids = self
            .notes
            .iter()
            .chain(self.deleted.iter().map(|d| &d.note));
        self.last_id = ids.map(|n| n.id).fold(self.last_id, u64::max) + 1;
        let note = Note {
            id: self.last_id,
            content: Content {
                items: vec![Item {
                    kind: ItemKind::Tick,
                    text: String::new(),
                    done: false,
                    due: None,
                }],
                ..look
            },
            frame: Frame::default(),
            label: None,
            on_phone: false,
        };
        self.notes.push(note.clone());
        note
    }

    /// Adds a note with one item on it.
    pub fn add_with(&mut self, text: String) -> Note {
        let mut note = self.add(None);
        note.content.items[0].text = text;
        self.set_content(note.id, note.content);
        self.notes.last().expect("it was just added").clone()
    }

    /// Returns false when the note no longer exists.
    pub fn set_content(&mut self, id: u64, content: Content) -> bool {
        let Some(note) = self.note_mut(id) else {
            return false;
        };
        note.content = content.cleaned();
        true
    }

    /// Remembers that these are done, or can never be done.
    pub fn settle(&mut self, ids: impl IntoIterator<Item = String>) {
        for id in ids {
            if !self.settled.contains(&id) {
                self.settled.push(id);
            }
        }
        let extra = self.settled.len().saturating_sub(MAX_SETTLED);
        self.settled.drain(..extra);
    }

    /// Takes over where a note's window is. Returns true when that changed.
    pub fn set_frame(&mut self, id: u64, frame: Frame) -> bool {
        self.note_mut(id).is_some_and(|note| note.put(frame))
    }

    pub fn with_note(&mut self, id: u64, change: impl FnOnce(&mut Note)) {
        if let Some(note) = self.note_mut(id) {
            change(note);
        }
    }

    /// Removes a note and remembers it for a while, unless there is nothing on it.
    pub fn delete(&mut self, id: u64, now: i64) -> bool {
        let Some(index) = self.notes.iter().position(|n| n.id == id) else {
            return false;
        };
        let note = self.notes.remove(index);
        if !note.content.is_blank() {
            self.deleted.push(Deleted {
                note,
                deleted_at: now,
            });
        }
        if self.deleted.len() > MAX_DELETED {
            self.deleted.remove(0);
        }
        true
    }

    /// Brings back the note with this id, or the newest deleted one.
    pub fn undo_delete(&mut self, id: Option<u64>) -> Option<Note> {
        let index = match id {
            Some(id) => self.deleted.iter().position(|d| d.note.id == id)?,
            None => self.deleted.len().checked_sub(1)?,
        };
        let note = self.deleted.remove(index).note;
        self.notes.push(note.clone());
        Some(note)
    }

    /// Forgets notes that were deleted long ago. Returns true when there were any.
    pub fn forget_old(&mut self, now: i64) -> bool {
        let before = self.deleted.len();
        self.deleted.retain(|d| now - d.deleted_at <= KEEP_DELETED);
        self.deleted.len() != before
    }

    /// Takes the notes from an older copy. Settings and deleted notes stay as they are now.
    pub fn take_notes_from(&mut self, copy: Board) {
        let on_phone = |id| {
            let deleted = self.deleted.iter().map(|d| &d.note);
            self.notes
                .iter()
                .chain(deleted)
                .any(|n| n.id == id && n.on_phone)
        };
        // What was picked then may since have been taken off the phone.
        let mut notes = copy.notes;
        for note in &mut notes {
            note.on_phone = on_phone(note.id);
        }
        self.notes = notes;
        self.deleted
            .retain(|d| self.notes.iter().all(|n| n.id != d.note.id));
        self.last_id = self.last_id.max(copy.last_id);
    }

    /// Repairs values that a hand-edited or older file could contain.
    pub fn cleaned(mut self) -> Self {
        let mut seen = std::collections::HashSet::new();
        self.notes.retain(|n| seen.insert(n.id));
        self.deleted.retain(|d| seen.insert(d.note.id));
        let deleted = self.deleted.iter_mut().map(|d| &mut d.note);
        for note in self.notes.iter_mut().chain(deleted) {
            note.content = std::mem::take(&mut note.content).cleaned();
            note.frame.width = side(note.frame.width, MIN_WIDTH, DEFAULT_WIDTH);
            note.frame.height = side(note.frame.height, MIN_HEIGHT, DEFAULT_HEIGHT);
        }
        self.new_notes = self.new_notes.cleaned();
        self.last_id = seen.into_iter().max().unwrap_or(0);
        self
    }
}

impl Phone {
    fn is_unused(&self) -> bool {
        *self == Self::default()
    }
}

impl NewNotes {
    pub fn cleaned(mut self) -> Self {
        self.style = self.style.cleaned();
        self
    }
}

fn side(value: f64, min: f64, fallback: f64) -> f64 {
    if value.is_finite() {
        value.clamp(min, MAX_SIDE)
    } else {
        fallback
    }
}

impl Content {
    fn cleaned(mut self) -> Self {
        truncate(&mut self.title);
        truncate(&mut self.subheading);
        self.items.truncate(MAX_ITEMS);
        for item in &mut self.items {
            truncate(&mut item.text);
            if item.kind == ItemKind::Text {
                item.done = false;
                item.due = None;
            }
            item.due = item.due.take().filter(|day| is_day(day));
        }
        self.style = self.style.cleaned();
        self
    }

    /// What to call this note in a list: its title, or else the first thing on it.
    pub fn name(&self) -> String {
        let items = self.items.iter().map(|item| &item.text);
        let mut texts = [&self.title, &self.subheading].into_iter().chain(items);
        let first = texts.find(|text| !text.trim().is_empty());
        first.map_or(String::new(), |text| text.chars().take(60).collect())
    }

    pub fn is_blank(&self) -> bool {
        self.title.is_empty()
            && self.subheading.is_empty()
            && self.items.iter().all(|item| item.text.is_empty())
    }
}

impl Style {
    pub fn is_see_through(&self) -> bool {
        self.solid < 100.0
    }

    fn cleaned(mut self) -> Self {
        if !is_colour(&self.background) {
            self.background = DEFAULT_BACKGROUND.into();
        }
        let font = &self.font;
        if font.is_empty() || font.len() > 200 || font.chars().any(char::is_control) {
            self.font = DEFAULT_FONT.into();
        }
        self.font_size = if self.font_size.is_finite() {
            self.font_size.clamp(10.0, 32.0)
        } else {
            Style::default().font_size
        };
        self.solid = if self.solid.is_finite() {
            self.solid.clamp(0.0, 100.0)
        } else {
            100.0
        };
        self
    }
}

fn truncate(text: &mut String) {
    if let Some((end, _)) = text.char_indices().nth(MAX_TEXT) {
        text.truncate(end);
    }
}

/// A real day, written as `2026-01-09`.
fn is_day(value: &str) -> bool {
    let parts: Vec<&str> = value.split('-').collect();
    let [year, month, day] = parts[..] else {
        return false;
    };
    let digits = |text: &str, many: usize| {
        (text.len() == many && text.bytes().all(|b| b.is_ascii_digit()))
            .then(|| text.parse::<u16>().ok())
            .flatten()
    };
    let (Some(year), Some(month), Some(day)) = (digits(year, 4), digits(month, 2), digits(day, 2))
    else {
        return false;
    };
    // Nobody means an earlier year. It is a typing mistake.
    let month = Month::try_from(month as u8);
    year >= 1900 && month.is_ok_and(|m| Date::from_calendar_date(year.into(), m, day as u8).is_ok())
}

fn is_colour(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests;

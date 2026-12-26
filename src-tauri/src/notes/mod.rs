//! Note data and the rules for changing it. Nothing here touches files or windows.

use serde::{Deserialize, Serialize};

pub const FORMAT_VERSION: u32 = 1;
pub const DEFAULT_WIDTH: f64 = 280.0;
pub const DEFAULT_HEIGHT: f64 = 300.0;
pub const MIN_WIDTH: f64 = 200.0;
pub const MIN_HEIGHT: f64 = 150.0;
const MAX_SIDE: f64 = 4000.0;
const MAX_DELETED: usize = 10;
const MAX_ITEMS: usize = 2000;
const MAX_TEXT: usize = 20_000;
const DEFAULT_BACKGROUND: &str = "#ffe27a";
const DEFAULT_FONT: &str = "Nunito";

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
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Style {
    pub background: String,
    pub font: String,
    pub font_size: f64,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            background: DEFAULT_BACKGROUND.into(),
            font: DEFAULT_FONT.into(),
            font_size: 15.0,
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
    pub style: Style,
    pub locked: bool,
}

/// Position in physical pixels, size in logical pixels. Windows and macOS place
/// monitors in physical pixels, while a note should look the same size on each.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    /// Missing until the note has been placed on a screen.
    #[serde(default)]
    pub position: Option<(i32, i32)>,
    pub width: f64,
    pub height: f64,
}

impl Default for Frame {
    fn default() -> Self {
        Self {
            position: None,
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub id: u64,
    #[serde(flatten)]
    pub content: Content,
    #[serde(default)]
    pub frame: Frame,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Board {
    pub version: u32,
    #[serde(default)]
    pub notes: Vec<Note>,
    /// Recently deleted notes, newest last. Never saved, so quitting clears them.
    #[serde(skip)]
    pub deleted: Vec<Note>,
    /// False until start at login has been set up once, so that turning it off sticks.
    #[serde(default)]
    pub startup_configured: bool,
}

impl Default for Board {
    fn default() -> Self {
        Self {
            version: FORMAT_VERSION,
            notes: Vec::new(),
            deleted: Vec::new(),
            startup_configured: false,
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

    /// Adds a blank note, in the style of `like` when given.
    pub fn add(&mut self, like: Option<u64>) -> Note {
        let like = like
            .and_then(|id| self.note(id))
            .map(|n| n.content.clone())
            .unwrap_or_default();
        let note = Note {
            id: self.next_id(),
            content: Content {
                style: like.style,
                hide_title: like.hide_title,
                hide_subheading: like.hide_subheading,
                items: vec![Item {
                    kind: ItemKind::Tick,
                    text: String::new(),
                    done: false,
                }],
                ..Content::default()
            },
            frame: Frame::default(),
        };
        self.notes.push(note.clone());
        note
    }

    fn next_id(&self) -> u64 {
        self.notes
            .iter()
            .chain(&self.deleted)
            .map(|n| n.id)
            .max()
            .unwrap_or(0)
            + 1
    }

    /// Returns false when the note no longer exists.
    pub fn set_content(&mut self, id: u64, content: Content) -> bool {
        let Some(note) = self.note_mut(id) else {
            return false;
        };
        note.content = content.cleaned();
        true
    }

    /// Returns true when the frame changed.
    pub fn set_frame(&mut self, id: u64, frame: Frame) -> bool {
        match self.note_mut(id) {
            Some(note) if note.frame != frame => {
                note.frame = frame;
                true
            }
            _ => false,
        }
    }

    pub fn delete(&mut self, id: u64) -> bool {
        let Some(index) = self.notes.iter().position(|n| n.id == id) else {
            return false;
        };
        self.deleted.push(self.notes.remove(index));
        if self.deleted.len() > MAX_DELETED {
            self.deleted.remove(0);
        }
        true
    }

    /// Brings back the note with this id, or the newest deleted one.
    pub fn undo_delete(&mut self, id: Option<u64>) -> Option<Note> {
        let index = match id {
            Some(id) => self.deleted.iter().position(|n| n.id == id)?,
            None => self.deleted.len().checked_sub(1)?,
        };
        let note = self.deleted.remove(index);
        self.notes.push(note.clone());
        Some(note)
    }

    /// Repairs values that a hand-edited or older file could contain.
    pub fn cleaned(mut self) -> Self {
        let mut seen = std::collections::HashSet::new();
        self.notes.retain(|n| seen.insert(n.id));
        for note in &mut self.notes {
            note.content = std::mem::take(&mut note.content).cleaned();
            note.frame.width = side(note.frame.width, MIN_WIDTH, DEFAULT_WIDTH);
            note.frame.height = side(note.frame.height, MIN_HEIGHT, DEFAULT_HEIGHT);
        }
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
            }
        }
        if !is_colour(&self.style.background) {
            self.style.background = DEFAULT_BACKGROUND.into();
        }
        let font = &self.style.font;
        if font.is_empty() || font.len() > 200 || font.chars().any(char::is_control) {
            self.style.font = DEFAULT_FONT.into();
        }
        self.style.font_size = if self.style.font_size.is_finite() {
            self.style.font_size.clamp(10.0, 32.0)
        } else {
            Style::default().font_size
        };
        self
    }
}

fn truncate(text: &mut String) {
    if let Some((end, _)) = text.char_indices().nth(MAX_TEXT) {
        text.truncate(end);
    }
}

fn is_colour(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests;

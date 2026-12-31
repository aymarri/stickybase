//! The window "Find or add": looks through all notes, and adds an item to one of them.
//!
//! A note's own window is the only thing that changes its text while the app is running.
//! Otherwise one of the two could overwrite what the other just did. So a change from here is
//! handed to that window, which makes it part of its own undo steps and saves it.

use crate::{
    notes::Item,
    state::App,
    windows::{self, id_of, label},
};
use serde::{Deserialize, Serialize};
use std::{
    fmt,
    sync::{
        mpsc::{channel, Receiver, RecvTimeoutError, Sender},
        Condvar, Mutex, MutexGuard, PoisonError,
    },
    thread,
    time::Duration,
};
use tauri::{
    AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    WindowEvent,
};

const LABEL: &str = "find";
const PATIENCE: Duration = Duration::from_secs(5);
/// How long the window stays ready after it was closed. Its page needs about 25 MB.
const KEEP_READY: Duration = Duration::from_secs(5 * 60);
/// Closing it for good takes a moment. A new one can't be made before that.
const CLOSING: Duration = Duration::from_secs(2);

/// What the page is told when its window opens again.
#[derive(Serialize, Clone)]
struct Opened<'a> {
    field: &'a str,
    /// It was closed, so nothing that was typed there is still needed.
    fresh: bool,
}

/// Decides when the hidden window may really close. It never does while someone opens it again.
#[derive(Default)]
pub struct Rest {
    state: Mutex<Resting>,
    changed: Condvar,
}

#[derive(Default)]
struct Resting {
    /// Goes up each time the window is opened or hidden, which ends every earlier wait.
    turn: u64,
    closing: bool,
}

impl Rest {
    fn lock(&self) -> MutexGuard<'_, Resting> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Ends any wait. If the window is closing at this moment, waits until it is gone.
    fn opening(&self) {
        let mut state = self.lock();
        state.turn += 1;
        self.changed.notify_all();
        let gone = self
            .changed
            .wait_timeout_while(state, CLOSING, |state| state.closing);
        drop(gone);
    }

    fn hidden(&self) -> u64 {
        let mut state = self.lock();
        state.turn += 1;
        self.changed.notify_all();
        state.turn
    }

    /// Waits, and says whether the window has to close now. False when it was used meanwhile.
    fn is_over(&self, turn: u64, wait: Duration) -> bool {
        let waited = self
            .changed
            .wait_timeout_while(self.lock(), wait, |state| state.turn == turn);
        let (mut state, _) = waited.unwrap_or_else(PoisonError::into_inner);
        if state.turn != turn {
            return false;
        }
        state.closing = true;
        true
    }

    fn closed(&self) {
        self.lock().closing = false;
        self.changed.notify_all();
    }
}

/// Hides the window, and closes it for good when nobody opens it for a while.
pub fn put_away(window: &WebviewWindow) {
    let _ = window.hide();
    let turn = window.state::<Rest>().hidden();
    let window = window.clone();
    thread::spawn(move || {
        let rest = window.state::<Rest>();
        if rest.is_over(turn, KEEP_READY) && window.destroy().is_err() {
            rest.closed();
        }
    });
}

/// Opens the window with the cursor in the field "find" or "add", or switches to it.
///
/// Loading its page takes up to half a second, and letters that are typed meanwhile are lost.
/// So closing it only hides it at first, and it is there at once for whoever needs it again soon.
/// Must not be called from a menu or a command that is not async: that freezes on Windows.
pub fn open(app: &AppHandle, field: &str) -> tauri::Result<()> {
    app.state::<Rest>().opening();
    if let Some(window) = app.get_webview_window(LABEL) {
        let fresh = !window.is_visible()?;
        app.emit_to(LABEL, "open", Opened { field, fresh })?;
        window.show()?;
        window.unminimize()?;
        return window.set_focus();
    }
    let url = WebviewUrl::App(format!("find.html#{field}").into());
    let window = WebviewWindowBuilder::new(app, LABEL, url)
        .title("Find or add")
        .inner_size(460.0, 480.0)
        .min_inner_size(320.0, 260.0)
        .maximizable(false)
        .center()
        .build()?;
    let this = window.clone();
    window.on_window_event(move |event| match event {
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            put_away(&this);
        }
        WindowEvent::Destroyed => this.state::<Rest>().closed(),
        _ => {}
    });
    // Windows may leave the keyboard with the app where the keys were pressed.
    window.set_focus()
}

/// Something that a note has to do to itself. The names match `Change` in src/model.ts.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "lowercase", tag = "do")]
pub enum Change {
    Tick {
        #[serde(flatten)]
        item: At,
        done: bool,
    },
    Add {
        text: String,
        /// Its own number, when a phone asked for it. A note does the same one only once.
        #[serde(skip_serializing_if = "Option::is_none")]
        id: Option<String>,
    },
    Delete {
        #[serde(flatten)]
        item: At,
        /// Whether it was ticked, to choose between two items with the same text.
        done: bool,
        id: String,
    },
}

impl Change {
    /// The number of something that must not happen twice.
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::Tick { .. } => None,
            Self::Add { id, .. } => id.as_deref(),
            Self::Delete { id, .. } => Some(id),
        }
    }
}

/// An item, as "Find or add" saw it. It may have moved since, so the text comes along.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct At {
    index: usize,
    text: String,
}

impl At {
    #[cfg(test)]
    pub fn new(index: usize, text: String) -> Self {
        Self { index, text }
    }

    pub fn index(&self) -> usize {
        self.index
    }
}

/// Why a note did not make a change. A note sends one of the first four, whose names match
/// `Problem` in src/model.ts.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Problem {
    NoteGone,
    ItemGone,
    Busy,
    Full,
    /// Nothing was changed.
    #[serde(skip)]
    NoAnswer,
    /// The note has the change, and may still make it.
    #[serde(skip)]
    Unsure,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::NoteGone => "That note is no longer there.",
            Self::ItemGone => "That item has changed or is gone.",
            Self::Busy => "Someone is changing that note right now. Try again.",
            Self::Full => "This note is full. It holds 2,000 items.",
            Self::NoAnswer => "The note did not answer, so nothing was changed. Try again.",
            Self::Unsure => "The note took too long to answer. Look at it before you try again.",
        })
    }
}

type Answer = Result<(), Problem>;

struct Edit {
    id: u64,
    note: u64,
    change: Change,
    taken: bool,
    answer: Sender<Answer>,
}

/// Changes on their way to a note.
#[derive(Default)]
pub struct Edits(Mutex<(u64, Vec<Edit>)>);

#[derive(Serialize)]
pub struct Task {
    id: u64,
    change: Change,
}

impl Edits {
    fn lock(&self) -> MutexGuard<'_, (u64, Vec<Edit>)> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn add(&self, note: u64, change: Change) -> (u64, Receiver<Answer>) {
        let (answer, answered) = channel();
        let mut inner = self.lock();
        inner.0 += 1;
        let id = inner.0;
        inner.1.push(Edit {
            id,
            note,
            change,
            taken: false,
            answer,
        });
        (id, answered)
    }

    /// Everything that waits for this note, each only once.
    fn take(&self, note: u64) -> Vec<Task> {
        let mut inner = self.lock();
        let waiting = inner.1.iter_mut().filter(|e| e.note == note && !e.taken);
        waiting
            .map(|edit| {
                edit.taken = true;
                Task {
                    id: edit.id,
                    change: edit.change.clone(),
                }
            })
            .collect()
    }

    fn answer(&self, note: u64, id: u64, answer: Answer) {
        let mut inner = self.lock();
        let found = inner.1.iter().position(|e| e.id == id && e.note == note);
        if let Some(at) = found {
            let _ = inner.1.remove(at).answer.send(answer);
        }
    }

    /// Takes a change back. Returns false when the note already has it.
    fn cancel(&self, id: u64) -> bool {
        let mut inner = self.lock();
        let Some(at) = inner.1.iter().position(|e| e.id == id) else {
            return false;
        };
        !inner.1.remove(at).taken
    }

    fn wait(&self, id: u64, answered: &Receiver<Answer>, patience: Duration) -> Answer {
        match answered.recv_timeout(patience) {
            Ok(answer) => answer,
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => {
                // The answer can arrive in between.
                let error = if self.cancel(id) {
                    Problem::NoAnswer
                } else {
                    Problem::Unsure
                };
                answered.try_recv().unwrap_or(Err(error))
            }
        }
    }
}

/// Hands a change to a note and waits until it is part of the note.
pub async fn ask(app: &AppHandle, note: u64, change: Change) -> Answer {
    if app.state::<App>().note(note).is_none() {
        return Err(Problem::NoteGone);
    }
    let app = app.clone();
    let wait = move || {
        let edits = app.state::<Edits>();
        let (id, answered) = edits.add(note, change);
        let _ = app.emit_to(label(note), "edit", ());
        edits.wait(id, &answered, PATIENCE)
    };
    tauri::async_runtime::spawn_blocking(wait)
        .await
        .unwrap_or(Err(Problem::Unsure))
}

/// A note asks what it has to change.
#[tauri::command]
pub fn take_edits(window: WebviewWindow, edits: State<'_, Edits>) -> Vec<Task> {
    id_of(window.label()).map_or(Vec::new(), |note| edits.take(note))
}

/// A note has made a change and saved it, or says why it could not.
#[tauri::command]
pub fn edit_done(
    window: WebviewWindow,
    edits: State<'_, Edits>,
    id: u64,
    problem: Option<Problem>,
) {
    if let Some(note) = id_of(window.label()) {
        edits.answer(note, id, problem.map_or(Ok(()), Err));
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    notes: Vec<FoundNote>,
    /// The note that something was added to last.
    add_to: Option<u64>,
    /// The notes could not be opened, so there is nothing to find or change.
    blocked: bool,
}

#[derive(Serialize)]
pub struct FoundNote {
    id: u64,
    name: String,
    title: String,
    subheading: String,
    background: String,
    items: Vec<Item>,
}

#[tauri::command]
pub fn find_notes(app: State<'_, App>) -> Found {
    let inner = app.lock();
    let notes = inner.board.notes.iter().map(|note| FoundNote {
        id: note.id,
        name: note.content.name(),
        title: note.content.title.clone(),
        subheading: note.content.subheading.clone(),
        background: note.content.style.background.clone(),
        items: note.content.items.clone(),
    });
    Found {
        notes: notes.collect(),
        add_to: inner.board.add_to,
        blocked: inner.blocked,
    }
}

#[tauri::command]
pub async fn find_tick(app: AppHandle, note: u64, item: At, done: bool) -> Result<(), String> {
    ask(&app, note, Change::Tick { item, done })
        .await
        .map_err(|problem| problem.to_string())
}

/// Adds an item to a note, or to a new note. Gives the note that it is on.
#[tauri::command]
pub async fn find_add(app: AppHandle, note: Option<u64>, text: String) -> Result<u64, String> {
    let text = text.trim().to_owned();
    if text.is_empty() {
        return Err("There is nothing to add yet.".into());
    }
    if app.state::<App>().lock().blocked {
        return Err("Your notes could not be opened, so nothing can be added.".into());
    }
    let note = match note {
        Some(note) => {
            ask(&app, note, Change::Add { text, id: None })
                .await
                .map_err(|problem| problem.to_string())?;
            note
        }
        None => windows::new_note_with(&app, text).map_err(|e| e.to_string())?,
    };
    app.state::<App>().change(|board| board.add_to = Some(note));
    Ok(note)
}

/// Shows a note on the desktop, with the keyboard in the item when there is one.
#[tauri::command]
pub async fn find_go(
    app: AppHandle,
    window: WebviewWindow,
    note: u64,
    item: Option<At>,
) -> Result<(), String> {
    let target = app.get_webview_window(&label(note));
    let target = target.filter(|_| app.state::<App>().note(note).is_some());
    let target = target.ok_or_else(|| Problem::NoteGone.to_string())?;
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        windows::go_to(&handle, &target, &window);
        let _ = handle.emit_to(target.label(), "found", item);
    })
    .await
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHORT: Duration = Duration::from_millis(10);

    fn milk() -> Change {
        Change::Add {
            text: "Milk".into(),
            id: None,
        }
    }

    #[test]
    fn a_note_gets_only_its_own_changes_and_each_one_once() {
        let edits = Edits::default();
        let (id, answered) = edits.add(1, milk());
        let _other = edits.add(2, milk());
        let tasks = edits.take(1);
        assert_eq!((tasks.len(), tasks[0].id), (1, id));
        assert_eq!(tasks[0].change, milk());
        assert!(edits.take(1).is_empty());
        // Another note can't answer for it.
        edits.answer(2, id, Ok(()));
        assert!(answered.try_recv().is_err());
        edits.answer(1, id, Ok(()));
        assert_eq!(edits.wait(id, &answered, SHORT), Ok(()));
    }

    #[test]
    fn a_change_that_nobody_took_is_not_made_later() {
        let edits = Edits::default();
        let (id, answered) = edits.add(1, milk());
        assert_eq!(edits.wait(id, &answered, SHORT), Err(Problem::NoAnswer));
        assert!(edits.take(1).is_empty());
    }

    #[test]
    fn it_does_not_promise_that_nothing_changed_when_the_note_has_the_change() {
        let edits = Edits::default();
        let (id, answered) = edits.add(1, milk());
        edits.take(1);
        assert_eq!(edits.wait(id, &answered, SHORT), Err(Problem::Unsure));
    }

    #[test]
    fn the_window_closes_only_when_nobody_used_it_meanwhile() {
        let rest = Rest::default();
        let turn = rest.hidden();
        assert!(rest.is_over(turn, SHORT));
        rest.closed();

        let turn = rest.hidden();
        rest.opening();
        assert!(!rest.is_over(turn, SHORT));
        // Hidden again: only the newest wait counts.
        let newest = rest.hidden();
        assert!(!rest.is_over(turn, SHORT));
        assert!(rest.is_over(newest, SHORT));
    }

    #[test]
    fn opening_ends_the_wait_at_once() {
        let rest = std::sync::Arc::new(Rest::default());
        let (turn, waiting) = (rest.hidden(), rest.clone());
        let wait = thread::spawn(move || waiting.is_over(turn, Duration::from_secs(60)));
        thread::sleep(SHORT);
        rest.opening();
        assert!(!wait.join().unwrap());
    }

    #[test]
    fn opening_waits_for_a_window_that_is_just_closing() {
        let rest = std::sync::Arc::new(Rest::default());
        assert!(rest.is_over(rest.hidden(), SHORT));
        let closing = rest.clone();
        let close = thread::spawn(move || {
            thread::sleep(SHORT);
            closing.closed();
        });
        rest.opening();
        assert!(!rest.lock().closing);
        close.join().unwrap();
    }

    #[test]
    fn the_page_gets_the_names_it_expects() {
        let item = At {
            index: 2,
            text: "Milk".into(),
        };
        let tick = serde_json::to_value(Change::Tick { item, done: true }).unwrap();
        assert_eq!(
            tick,
            serde_json::json!({ "do": "tick", "index": 2, "text": "Milk", "done": true })
        );
        for (name, problem) in [
            ("note-gone", Problem::NoteGone),
            ("item-gone", Problem::ItemGone),
            ("busy", Problem::Busy),
            ("full", Problem::Full),
        ] {
            assert_eq!(
                serde_json::from_value::<Problem>(name.into()).unwrap(),
                problem
            );
        }
        let add = serde_json::to_value(milk()).unwrap();
        assert_eq!(add, serde_json::json!({ "do": "add", "text": "Milk" }));
        let delete = Change::Delete {
            item: At::new(2, "Milk".into()),
            done: false,
            id: "5-1".into(),
        };
        assert_eq!(
            serde_json::to_value(delete).unwrap(),
            serde_json::json!({ "do": "delete", "index": 2, "text": "Milk", "done": false, "id": "5-1" })
        );
    }
}

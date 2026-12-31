use super::*;

fn tick(text: &str, done: bool) -> Item {
    Item {
        kind: ItemKind::Tick,
        text: text.into(),
        done,
        due: None,
    }
}

const NOW: i64 = 1_800_000_000;
const DAY: i64 = 24 * 60 * 60;

fn add(board: &mut Board, title: &str) -> Note {
    let id = board.add(None).id;
    let mut content = board.note(id).unwrap().content.clone();
    content.title = title.into();
    board.set_content(id, content);
    board.note(id).unwrap().clone()
}

#[test]
fn new_notes_get_different_ids_and_one_empty_tickbox() {
    let mut board = Board::default();
    let a = board.add(None);
    let b = board.add(None);
    assert_ne!(a.id, b.id);
    assert_eq!(a.content.items, vec![tick("", false)]);
}

#[test]
fn a_new_note_copies_the_style_of_the_note_it_came_from() {
    let mut board = Board::default();
    let a = board.add(None);
    let mut content = a.content.clone();
    content.title = "Shopping".into();
    content.style.background = "#aabbcc".into();
    board.set_content(a.id, content);
    let b = board.add(Some(a.id));
    assert_eq!(b.content.style.background, "#aabbcc");
    assert_eq!(b.content.title, "");
}

#[test]
fn a_deleted_note_comes_back_whole() {
    let mut board = Board::default();
    let a = board.add(None);
    let mut content = a.content.clone();
    content.items = vec![tick("Buy milk", true), tick("Call the bank", false)];
    board.set_content(a.id, content);
    let before = board.note(a.id).unwrap().clone();
    assert!(board.delete(a.id, NOW));
    assert!(board.notes.is_empty());
    assert_eq!(board.undo_delete(None), Some(before.clone()));
    assert_eq!(board.notes, vec![before]);
    assert_eq!(board.undo_delete(None), None);
}

#[test]
fn a_new_note_never_takes_the_id_of_a_deleted_one() {
    let mut board = Board::default();
    let a = add(&mut board, "a");
    board.delete(a.id, NOW);
    let b = board.add(None);
    assert_ne!(a.id, b.id);
    board.undo_delete(None);
    assert_eq!(board.notes.len(), 2);
}

#[test]
fn saving_to_a_deleted_note_does_nothing() {
    let mut board = Board::default();
    let a = board.add(None);
    board.delete(a.id, NOW);
    assert!(!board.set_content(a.id, Content::default()));
    assert!(!board.delete(a.id, NOW));
}

#[test]
fn bad_style_values_fall_back_to_something_readable() {
    let mut board = Board::default();
    let a = board.add(None);
    for bad in ["red", "#12345", "#12345g", "url(x)", "#ééé"] {
        let mut content = Content::default();
        content.style.background = bad.into();
        content.style.font = "Evil\nfont".into();
        content.style.font_size = 900.0;
        board.set_content(a.id, content);
        let style = &board.note(a.id).unwrap().content.style;
        assert_eq!(style.background, Style::default().background);
        assert_eq!(style.font, Style::default().font);
        assert_eq!(style.font_size, 32.0);
    }
}

#[test]
fn long_text_is_cut_between_characters() {
    let mut text = "é".repeat(MAX_TEXT + 5);
    truncate(&mut text);
    assert_eq!(text.chars().count(), MAX_TEXT);
}

#[test]
fn cleaning_repairs_duplicate_ids_and_impossible_sizes() {
    let mut board = Board::default();
    let a = board.add(None);
    board.notes.push(a.clone());
    board.notes[0].frame.width = -5.0;
    board.notes[0].frame.height = f64::NAN;
    let board = board.cleaned();
    assert_eq!(board.notes.len(), 1);
    assert_eq!(board.notes[0].frame.width, MIN_WIDTH);
    assert_eq!(board.notes[0].frame.height, DEFAULT_HEIGHT);
}

#[test]
fn a_file_with_missing_fields_still_loads() {
    let board: Board =
        serde_json::from_str(r#"{"version":1,"notes":[{"id":4,"title":"Hi"}]}"#).unwrap();
    assert_eq!(board.notes[0].content.title, "Hi");
    assert_eq!(board.notes[0].frame, Frame::default());
}

#[test]
fn each_deleted_note_can_be_undone_by_itself() {
    let mut board = Board::default();
    let a = add(&mut board, "a");
    let b = add(&mut board, "b");
    board.delete(a.id, NOW);
    board.delete(b.id, NOW);
    assert_eq!(board.undo_delete(Some(a.id)).map(|n| n.id), Some(a.id));
    assert_eq!(board.undo_delete(Some(a.id)), None);
    assert_eq!(board.undo_delete(None).map(|n| n.id), Some(b.id));
}

#[test]
fn hidden_headings_keep_their_text_and_older_files_show_them() {
    let old: Content = serde_json::from_str(r#"{"title":"Today"}"#).unwrap();
    assert!(!old.hide_title && !old.hide_subheading);

    let mut board = Board::default();
    let id = board.add(None).id;
    let hidden = Content {
        title: "Today".into(),
        hide_title: true,
        ..Content::default()
    };
    board.set_content(id, hidden);
    let saved = serde_json::to_string(&board).unwrap();
    let board: Board = serde_json::from_str(&saved).unwrap();
    let content = &board.note(id).unwrap().content;
    assert!(content.hide_title && content.title == "Today");
}

#[test]
fn a_new_note_hides_the_same_headings_but_copies_no_text() {
    let mut board = Board::default();
    let id = board.add(None).id;
    let hidden = Content {
        title: "Today".into(),
        hide_title: true,
        ..Content::default()
    };
    board.set_content(id, hidden);
    let new = board.add(Some(id)).content;
    assert!(new.hide_title && !new.hide_subheading && new.title.is_empty());
}

/// Written by version 0.2.0, apart from the text.
const FROM_0_2_0: &str = r##"{
  "version": 1,
  "notes": [
    {
      "id": 3,
      "title": "Today",
      "subheading": "Saturday errands",
      "hideTitle": false,
      "hideSubheading": true,
      "items": [
        { "kind": "tick", "text": "Buy milk", "done": true },
        { "kind": "text", "text": "Library shuts at 7", "done": false }
      ],
      "style": { "background": "#a9d5f7", "font": "Lora", "fontSize": 18.0 },
      "locked": true,
      "frame": { "position": [1616, 24], "width": 280.0, "height": 300.0 }
    }
  ],
  "startupConfigured": true
}"##;

/// Version 1.3.1 adds this, and an older one ignores it.
fn remove_solid(style: &mut serde_json::Value) {
    let solid = style.as_object_mut().unwrap().remove("solid");
    assert_eq!(solid, Some(100.0.into()));
}

#[test]
fn a_file_from_0_2_0_loads_unchanged() {
    let board = serde_json::from_str::<Board>(FROM_0_2_0).unwrap().cleaned();
    let old: serde_json::Value = serde_json::from_str(FROM_0_2_0).unwrap();
    let mut new = serde_json::to_value(&board).unwrap();
    // The new version adds these, and an older one ignores them.
    let extra = new["notes"][0].as_object_mut().unwrap();
    assert_eq!(extra.remove("finishedLast"), Some(false.into()));
    remove_solid(&mut new["notes"][0]["style"]);
    let extra = new.as_object_mut().unwrap();
    assert_eq!(extra.remove("deleted"), Some(serde_json::json!([])));
    assert!(extra.remove("newNotes").is_some());
    assert!(extra.remove("findKeys").is_some());
    assert_eq!(new, old);
}

#[test]
fn deleted_notes_are_saved_with_the_rest() {
    let mut board = Board::default();
    let a = add(&mut board, "Lisbon");
    board.delete(a.id, NOW);
    let saved = serde_json::to_string(&board).unwrap();
    let mut board = serde_json::from_str::<Board>(&saved).unwrap().cleaned();
    assert_eq!(board.undo_delete(None), Some(a));
}

#[test]
fn deleted_notes_are_forgotten_after_30_days() {
    let mut board = Board::default();
    let (a, b) = (add(&mut board, "a"), add(&mut board, "b"));
    board.delete(a.id, NOW);
    board.delete(b.id, NOW + DAY);
    assert!(!board.forget_old(NOW + 30 * DAY));
    // A clock that went backwards must not remove anything.
    assert!(!board.forget_old(NOW - 400 * DAY));
    assert!(board.forget_old(NOW + 30 * DAY + 1));
    assert_eq!(board.undo_delete(None), Some(b));
    assert_eq!(board.undo_delete(None), None);
}

#[test]
fn only_the_last_ten_are_kept_and_blank_notes_do_not_count() {
    let mut board = Board::default();
    let ids: Vec<u64> = (0..12).map(|_| add(&mut board, "x").id).collect();
    for id in &ids {
        board.delete(*id, NOW);
    }
    let blank = board.add(None).id;
    assert!(board.delete(blank, NOW));
    let kept: Vec<u64> = board.deleted.iter().map(|d| d.note.id).collect();
    assert_eq!(kept, ids[2..]);
    assert!(board.add(None).id > blank);
}

#[test]
fn a_new_note_moves_finished_items_like_the_one_it_came_from() {
    let mut board = Board::default();
    let a = board.add(None);
    let content = Content {
        finished_last: true,
        ..a.content
    };
    board.set_content(a.id, content);
    assert!(board.add(Some(a.id)).content.finished_last);
    assert!(!board.add(None).content.finished_last);
    board.new_notes.finished_last = true;
    board.new_notes.style.background = "#aabbcc".into();
    let new = board.add(None).content;
    assert!(new.finished_last && new.style.background == "#aabbcc");
}

#[test]
fn going_back_to_a_copy_never_leaves_a_note_both_there_and_deleted() {
    let mut board = Board::default();
    let (a, b) = (add(&mut board, "a"), add(&mut board, "b"));
    let copy = board.clone();
    let c = add(&mut board, "c");
    board.delete(a.id, NOW);
    board.delete(c.id, NOW);
    board.startup_configured = true;
    board.take_notes_from(copy);
    assert_eq!(board.notes, vec![a, b]);
    assert!(board.startup_configured);
    assert_eq!(board.undo_delete(None), Some(c.clone()));
    assert_eq!(board.undo_delete(None), None);
    assert!(board.add(None).id > c.id);
}

#[test]
fn the_keys_for_find_or_add_are_on_until_someone_turns_them_off() {
    // From a version that did not have them.
    let board: Board = serde_json::from_str(r#"{ "version": 1 }"#).unwrap();
    assert!(board.find_keys.is_some());
    let board = Board {
        find_keys: None,
        ..board
    };
    let again: Board = serde_json::from_str(&serde_json::to_string(&board).unwrap()).unwrap();
    assert_eq!(again.find_keys, None);
}

#[test]
fn a_note_can_start_with_an_item() {
    let mut board = Board::default();
    let note = board.add_with("Milk".into());
    assert_eq!(note.content.items.len(), 1);
    assert_eq!(note.content.items[0].text, "Milk");
    assert_eq!(board.notes, [note]);
}

/// Written by version 1.0.0, apart from the text.
const FROM_1_0_0: &str = r##"{
  "version": 1,
  "notes": [
    {
      "id": 3,
      "title": "Today",
      "subheading": "",
      "hideTitle": false,
      "hideSubheading": true,
      "items": [
        { "kind": "tick", "text": "Buy milk", "done": true },
        { "kind": "text", "text": "Library shuts at 7", "done": false }
      ],
      "finishedLast": true,
      "style": { "background": "#a9d5f7", "font": "Lora", "fontSize": 18.0 },
      "locked": true,
      "frame": {
        "position": [1616, 24], "width": 280.0, "height": 300.0,
        "screen": { "id": "DISPLAY1", "x": 0, "y": 0, "width": 1920, "height": 1080 }
      }
    }
  ],
  "deleted": [],
  "newNotes": { "background": "#ffe27a", "font": "Nunito", "fontSize": 15.0, "finishedLast": false },
  "findKeys": "Control+Alt+KeyN",
  "addTo": 3,
  "startupConfigured": true
}"##;

#[test]
fn a_file_from_1_0_0_loads_and_saves_unchanged_apart_from_being_solid() {
    let board = serde_json::from_str::<Board>(FROM_1_0_0).unwrap().cleaned();
    let old: serde_json::Value = serde_json::from_str(FROM_1_0_0).unwrap();
    let mut new = serde_json::to_value(&board).unwrap();
    remove_solid(&mut new["notes"][0]["style"]);
    remove_solid(&mut new["newNotes"]);
    assert_eq!(new, old);
}

fn cleaned_due(item: &str) -> Option<String> {
    let file = format!(r#"{{"version":1,"notes":[{{"id":1,"items":[{item}]}}]}}"#);
    let board = serde_json::from_str::<Board>(&file).unwrap().cleaned();
    assert_eq!(board.notes[0].content.items[0].text, "Milk");
    board.notes[0].content.items[0].due.clone()
}

#[test]
fn a_date_survives_saving_deleting_and_coming_back() {
    let mut board = Board::default();
    let id = board.add(None).id;
    let mut content = board.note(id).unwrap().content.clone();
    content.items[0] = Item {
        due: Some("2028-02-29".into()),
        ..tick("Milk", true)
    };
    board.set_content(id, content.clone());
    board.delete(id, NOW);
    let saved = serde_json::to_string(&board).unwrap();
    let mut board = serde_json::from_str::<Board>(&saved).unwrap().cleaned();
    assert_eq!(board.undo_delete(None).unwrap().content, content);
}

#[test]
fn a_bad_date_goes_and_everything_else_stays() {
    let item = |due: &str| format!(r#"{{"kind":"tick","text":"Milk","due":{due}}}"#);
    for good in ["2026-01-09", "2028-02-29", "1999-12-31"] {
        assert_eq!(
            cleaned_due(&item(&format!("{good:?}"))).as_deref(),
            Some(good)
        );
    }
    for bad in [
        r#""2026-02-30""#,
        r#""2026-02-29""#,
        r#""2026-13-01""#,
        r#""2026-00-10""#,
        r#""2026-1-9""#,
        r#""0002-01-09""#,
        r#""+026-01-09""#,
        r#""2026-01-09T00:00""#,
        r#""tomorrow""#,
        r#""""#,
        "null",
        "20260109",
        r#"["2026-01-09"]"#,
        r#"{"day":9}"#,
    ] {
        assert_eq!(cleaned_due(&item(bad)), None, "{bad}");
    }
}

#[test]
fn only_an_item_with_a_tickbox_has_a_date() {
    let line = r#"{"kind":"text","text":"Milk","due":"2026-01-09"}"#;
    assert_eq!(cleaned_due(line), None);
}

fn at(position: (i32, i32)) -> Frame {
    Frame {
        position: Some(position),
        ..Frame::default()
    }
}

/// Like `placement::nearby` on a screen where the note has to move 80 to the left to fit.
fn as_it_is(frame: &Frame) -> Spot {
    (frame.position.unwrap(), None)
}
fn inward(frame: &Frame) -> Spot {
    let (x, y) = frame.position.unwrap();
    ((x - 80, y), None)
}

fn placed(position: (i32, i32)) -> Note {
    let mut note = Board::default().add(None);
    note.put(at(position));
    note
}

fn move_to(note: &mut Note, position: (i32, i32)) {
    let frame = Frame {
        position: Some(position),
        ..note.shown()
    };
    assert!(note.put(frame));
}

#[test]
fn shrinking_and_opening_many_times_changes_nothing() {
    let mut note = placed((1616, 24));
    note.frame.width = 333.0;
    let before = note.frame.clone();
    for _ in 0..20 {
        note.shrink(as_it_is);
        assert!(note.is_shrunk());
        assert_eq!(note.shown().position, Some((1616, 24)));
        assert_eq!((note.shown().width, note.shown().height), LABEL_SIZE);
        assert_eq!(note.frame, before, "the full size and place are kept");
        // Also where a note is only partly on the screen: that is where someone put it.
        note.unshrink(inward);
        assert_eq!(note.shown(), before);
    }
}

#[test]
fn a_label_that_was_moved_opens_its_note_there_and_goes_back_to_its_own_spot() {
    let mut note = placed((300, 200));
    note.shrink(as_it_is);
    move_to(&mut note, (1700, 500));
    assert_eq!(note.frame.position, Some((300, 200)));
    for _ in 0..5 {
        note.unshrink(inward);
        assert_eq!(note.shown().position, Some((1620, 500)));
        note.shrink(inward);
        assert_eq!(note.shown().position, Some((1700, 500)));
    }
}

#[test]
fn a_note_that_was_moved_while_it_was_open_shrinks_where_it_is() {
    let mut note = placed((300, 200));
    note.shrink(as_it_is);
    note.unshrink(as_it_is);
    move_to(&mut note, (50, 60));
    note.shrink(as_it_is);
    assert_eq!(note.shown().position, Some((50, 60)));
}

#[test]
fn a_new_display_scale_keeps_a_note_and_its_label_together() {
    for shrunk in [true, false] {
        let mut note = placed((1616, 24));
        note.shrink(as_it_is);
        if !shrunk {
            note.unshrink(as_it_is);
        }
        let before = note.clone();
        let (seen, other) = (note.shown(), note.unseen().unwrap());
        let scaled = |frame: &Frame, x| Frame {
            position: Some((x, 24)),
            ..frame.clone()
        };
        note.put_scaled(scaled(&seen, 1500), Some((1400, 24)));
        assert_eq!(note.shown().position, Some((1500, 24)));
        // The other one is where it was told to be, and not where the note was moved to.
        let mut turned = note.clone();
        if shrunk {
            turned.unshrink(inward);
        } else {
            turned.shrink(inward);
        }
        assert_eq!(turned.shown().position, Some((1400, 24)));
        note.put_scaled(seen, other.position);
        assert_eq!(note, before);
    }
}

#[test]
fn an_older_version_opens_a_shrunk_note_at_its_full_size() {
    let mut board = Board::default();
    let id = board.add(None).id;
    board.set_frame(id, at((300, 200)));
    board.with_note(id, |note| note.shrink(as_it_is));
    let saved = serde_json::to_value(&board).unwrap();
    assert_eq!(saved["notes"][0]["label"]["shrunk"], true);
    let frame = &saved["notes"][0]["frame"];
    assert_eq!(frame["width"], DEFAULT_WIDTH);
    assert_eq!(frame["position"], serde_json::json!([300, 200]));
    let back: Board = serde_json::from_value(saved).unwrap();
    assert_eq!(back.note(id), board.note(id));
}

#[test]
fn a_bad_label_does_not_make_the_file_unreadable() {
    for bad in ["7", "null", "{}", r#"{"shrunk":true,"position":"here"}"#] {
        let text = format!(r#"{{"version":1,"notes":[{{"id":1,"title":"a","label":{bad}}}]}}"#);
        let board: Board = serde_json::from_str(&text).unwrap();
        assert_eq!(board.notes[0].content.title, "a");
        assert!(!board.notes[0].is_shrunk());
    }
}

#[test]
fn a_note_is_solid_unless_someone_chose_otherwise() {
    let solid = |json: &str| {
        let style: Style = serde_json::from_str(json).unwrap();
        style.cleaned().solid
    };
    assert_eq!(solid("{}"), 100.0, "saved by an older version");
    assert_eq!(solid(r#"{"solid":80}"#), 80.0);
    assert_eq!(solid(r#"{"solid":0}"#), 0.0);
    assert_eq!(solid(r#"{"solid":-5}"#), 0.0);
    assert_eq!(solid(r#"{"solid":900}"#), 100.0);
}

#[test]
fn a_note_is_on_the_phone_only_when_someone_picks_it() {
    let mut board = Board::default();
    let a = add(&mut board, "a");
    assert!(!a.on_phone && board.phone == Phone::default());
    let unused = serde_json::to_value(&board).unwrap();
    assert!(unused.get("phone").is_none() && unused["notes"][0].get("onPhone").is_none());

    board.with_note(a.id, |note| note.on_phone = true);
    // The plus button copies how a note looks, and not this.
    assert!(!board.add(Some(a.id)).on_phone);
    board.phone.folder = Some("G:\\My Drive".into());
    let saved = serde_json::to_string(&board).unwrap();
    let again = serde_json::from_str::<Board>(&saved).unwrap().cleaned();
    assert_eq!(again.notes, board.notes);
    assert_eq!(again.phone, board.phone);
}

#[test]
fn going_back_to_a_copy_puts_no_note_back_on_the_phone() {
    let mut board = Board::default();
    let ids = ["a", "b", "c"].map(|text| add(&mut board, text).id);
    board.with_note(ids[0], |note| note.on_phone = true);
    board.with_note(ids[1], |note| note.on_phone = true);
    let copy = board.clone();
    board.with_note(ids[0], |note| note.on_phone = false);
    board.with_note(ids[2], |note| note.on_phone = true);
    board.delete(ids[2], NOW);
    board.take_notes_from(copy);
    let picked: Vec<bool> = board.notes.iter().map(|note| note.on_phone).collect();
    assert_eq!(picked, [false, true, true]);
}

#[test]
fn only_the_newest_settled_numbers_are_kept() {
    let mut board = Board::default();
    assert!(serde_json::to_value(&board)
        .unwrap()
        .get("settled")
        .is_none());
    board.settle(["a".into(), "b".into(), "a".into()]);
    assert_eq!(board.settled, ["a", "b"]);
    board.settle((0..MAX_SETTLED).map(|i| i.to_string()));
    assert_eq!(board.settled.len(), MAX_SETTLED);
    assert_eq!(board.settled[0], "0");
    // Going back to an older copy of the notes must not make a phone's file count again.
    board.take_notes_from(Board::default());
    assert_eq!(board.settled.len(), MAX_SETTLED);
}

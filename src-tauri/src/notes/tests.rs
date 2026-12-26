use super::*;

fn tick(text: &str, done: bool) -> Item {
    Item {
        kind: ItemKind::Tick,
        text: text.into(),
        done,
    }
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
    assert!(board.delete(a.id));
    assert!(board.notes.is_empty());
    assert_eq!(board.undo_delete(None), Some(before.clone()));
    assert_eq!(board.notes, vec![before]);
    assert_eq!(board.undo_delete(None), None);
}

#[test]
fn a_new_note_never_takes_the_id_of_a_deleted_one() {
    let mut board = Board::default();
    let a = board.add(None);
    board.delete(a.id);
    let b = board.add(None);
    assert_ne!(a.id, b.id);
    board.undo_delete(None);
    assert_eq!(board.notes.len(), 2);
}

#[test]
fn saving_to_a_deleted_note_does_nothing() {
    let mut board = Board::default();
    let a = board.add(None);
    board.delete(a.id);
    assert!(!board.set_content(a.id, Content::default()));
    assert!(!board.delete(a.id));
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
    let a = board.add(None);
    let b = board.add(None);
    board.delete(a.id);
    board.delete(b.id);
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

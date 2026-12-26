use super::*;

fn board(title: &str) -> Board {
    let mut board = Board::default();
    let id = board.add(None).id;
    let mut content = board.note(id).unwrap().content.clone();
    content.title = title.into();
    board.set_content(id, content);
    board
}

fn setup() -> (tempfile::TempDir, Storage) {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path().join("data"));
    (dir, storage)
}

#[test]
fn nothing_saved_is_a_first_run() {
    let (_dir, mut s) = setup();
    assert_eq!(s.load().unwrap(), Loaded::FirstRun);
}

#[test]
fn what_is_saved_comes_back() {
    let (_dir, mut s) = setup();
    s.save(&board("One")).unwrap();
    assert_eq!(s.load().unwrap(), Loaded::Notes(board("One")));
}

#[test]
fn a_damaged_file_falls_back_to_the_previous_save() {
    let (_dir, mut s) = setup();
    s.save(&board("One")).unwrap();
    s.save(&board("Two")).unwrap();
    let main = s.folder.join(MAIN);
    fs::write(&main, "{\"version\":1,\"notes\":[{").unwrap();
    assert_eq!(s.load().unwrap(), Loaded::FromBackup(board("One")));
    assert!(s.folder.join("damaged-1-notes.json").exists());

    // The next save must not replace the good backup with the damaged file.
    s.save(&board("Three")).unwrap();
    assert_eq!(read(&s.folder.join(BACKUP)).ok(), Some(board("One")));
    assert_eq!(s.load().unwrap(), Loaded::Notes(board("Three")));
}

#[test]
fn a_crash_between_the_two_swaps_loses_nothing_older() {
    let (_dir, mut s) = setup();
    s.save(&board("One")).unwrap();
    fs::rename(s.folder.join(MAIN), s.folder.join(BACKUP)).unwrap();
    assert_eq!(s.load().unwrap(), Loaded::FromBackup(board("One")));
}

#[test]
fn an_empty_file_counts_as_damaged() {
    let (_dir, mut s) = setup();
    s.save(&board("One")).unwrap();
    fs::write(s.folder.join(MAIN), "").unwrap();
    assert_eq!(s.load().unwrap(), Loaded::Unreadable);
    assert!(s.folder.join("damaged-1-notes.json").exists());
}

#[test]
fn two_damaged_files_are_both_kept_aside() {
    let (_dir, mut s) = setup();
    s.save(&board("One")).unwrap();
    s.save(&board("Two")).unwrap();
    fs::write(s.folder.join(MAIN), "x").unwrap();
    fs::write(s.folder.join(BACKUP), "y").unwrap();
    assert_eq!(s.load().unwrap(), Loaded::Unreadable);
    assert!(s.folder.join("damaged-1-notes.json").exists());
    assert!(s.folder.join("damaged-1-notes.backup.json").exists());
}

#[test]
fn a_file_from_a_later_version_is_refused_and_left_alone() {
    let (_dir, mut s) = setup();
    fs::create_dir_all(&s.folder).unwrap();
    let text = r#"{"version":99,"somethingNew":true}"#;
    fs::write(s.folder.join(MAIN), text).unwrap();
    assert!(matches!(s.load(), Err(LoadError::TooNew)));
    assert_eq!(fs::read_to_string(s.folder.join(MAIN)).unwrap(), text);
}

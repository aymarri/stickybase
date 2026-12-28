use super::*;

const DAY: &str = "2026-12-27";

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
    assert_eq!(s.load(DAY).unwrap(), Loaded::FirstRun);
}

#[test]
fn what_is_saved_comes_back() {
    let (_dir, mut s) = setup();
    s.save(&board("One"), DAY).unwrap();
    assert_eq!(s.load(DAY).unwrap(), Loaded::Notes(board("One")));
}

#[test]
fn a_damaged_file_falls_back_to_the_previous_save() {
    let (_dir, mut s) = setup();
    s.save(&board("One"), DAY).unwrap();
    s.save(&board("Two"), DAY).unwrap();
    let main = s.folder.join(MAIN);
    fs::write(&main, "{\"version\":1,\"notes\":[{").unwrap();
    assert_eq!(s.load(DAY).unwrap(), Loaded::FromBackup(board("One")));
    assert!(s.folder.join("damaged-1-notes.json").exists());

    // The next save must not replace the good backup with the damaged file.
    s.save(&board("Three"), DAY).unwrap();
    assert_eq!(read(&s.folder.join(BACKUP)).ok(), Some(board("One")));
    assert_eq!(s.load(DAY).unwrap(), Loaded::Notes(board("Three")));
}

#[test]
fn a_crash_between_the_two_swaps_loses_nothing_older() {
    let (_dir, mut s) = setup();
    s.save(&board("One"), DAY).unwrap();
    fs::rename(s.folder.join(MAIN), s.folder.join(BACKUP)).unwrap();
    assert_eq!(s.load(DAY).unwrap(), Loaded::FromBackup(board("One")));
}

#[test]
fn trying_again_after_only_the_first_swap_worked_puts_it_right() {
    let (_dir, mut s) = setup();
    s.save(&board("One"), DAY).unwrap();
    s.save(&board("Two"), DAY).unwrap();
    // What a save leaves behind when the second swap is refused.
    fs::rename(s.folder.join(MAIN), s.folder.join(BACKUP)).unwrap();
    fs::write(s.folder.join(TEMP), "half").unwrap();
    s.save(&board("Three"), DAY).unwrap();
    assert_eq!(s.load(DAY).unwrap(), Loaded::Notes(board("Three")));
    assert_eq!(read(&s.folder.join(BACKUP)).ok(), Some(board("Two")));
    assert!(!s.folder.join(TEMP).exists());
}

#[test]
fn an_empty_file_counts_as_damaged() {
    let (_dir, mut s) = setup();
    s.save(&board("One"), DAY).unwrap();
    fs::write(s.folder.join(MAIN), "").unwrap();
    assert_eq!(s.load(DAY).unwrap(), Loaded::Unreadable);
    assert!(s.folder.join("damaged-1-notes.json").exists());
}

#[test]
fn two_damaged_files_are_both_kept_aside() {
    let (_dir, mut s) = setup();
    s.save(&board("One"), DAY).unwrap();
    s.save(&board("Two"), DAY).unwrap();
    fs::write(s.folder.join(MAIN), "x").unwrap();
    fs::write(s.folder.join(BACKUP), "y").unwrap();
    assert_eq!(s.load(DAY).unwrap(), Loaded::Unreadable);
    assert!(s.folder.join("damaged-1-notes.json").exists());
    assert!(s.folder.join("damaged-1-notes.backup.json").exists());
}

#[test]
fn a_file_from_a_later_version_is_refused_and_left_alone() {
    let (_dir, mut s) = setup();
    fs::create_dir_all(&s.folder).unwrap();
    let text = r#"{"version":99,"somethingNew":true}"#;
    fs::write(s.folder.join(MAIN), text).unwrap();
    assert!(matches!(s.load(DAY), Err(LoadError::TooNew)));
    assert_eq!(fs::read_to_string(s.folder.join(MAIN)).unwrap(), text);
}

/// The day and the note in each copy, newest first.
fn copies(s: &Storage, today: &str) -> Vec<(String, String)> {
    let copies = s.copies(today).into_iter();
    copies.map(|c| (c.day, c.notes[0].clone())).collect()
}

fn pair(day: &str, title: &str) -> (String, String) {
    (day.into(), title.into())
}

#[test]
fn the_first_change_of_a_day_keeps_how_the_notes_were_before_it() {
    let (_dir, mut s) = setup();
    // There is nothing to copy before the very first save.
    s.save(&board("One"), "2026-12-20").unwrap();
    s.save(&board("Two"), "2026-12-20").unwrap();
    assert_eq!(copies(&s, "2026-12-20"), []);
    // A new day, also when the app was never closed.
    s.save(&board("Three"), "2026-12-21").unwrap();
    s.save(&board("Four"), "2026-12-21").unwrap();
    assert_eq!(copies(&s, "2026-12-21"), [pair("2026-12-21", "Two")]);
    // Starting again on the same day does not replace it.
    let mut s = Storage::new(s.folder.clone());
    s.save(&board("Five"), "2026-12-21").unwrap();
    assert_eq!(copies(&s, "2026-12-21"), [pair("2026-12-21", "Two")]);
}

#[test]
fn the_newest_seven_are_kept_also_after_a_long_time_away() {
    let (_dir, mut s) = setup();
    for day in 1..=9 {
        s.save(&board(&day.to_string()), &format!("2026-11-{day:02}"))
            .unwrap();
    }
    let days =
        |s: &Storage| -> Vec<String> { copies(s, DAY).into_iter().map(|(day, _)| day).collect() };
    let expected: Vec<String> = (3..=9).rev().map(|d| format!("2026-11-{d:02}")).collect();
    assert_eq!(days(&s), expected);
    s.save(&board("back"), DAY).unwrap();
    assert_eq!(days(&s).len(), 7);
    assert_eq!(copies(&s, DAY)[0], pair(DAY, "9"));
    assert_eq!(days(&s)[6], "2026-11-04");
}

#[test]
fn a_clock_that_goes_backwards_loses_nothing() {
    let (_dir, mut s) = setup();
    s.save(&board("0"), "2026-12-01").unwrap();
    for day in 10..=16 {
        s.save(&board(&day.to_string()), &format!("2026-12-{day}"))
            .unwrap();
    }
    // To a day that has a copy: that one stays as it is.
    s.save(&board("again"), "2026-12-12").unwrap();
    assert!(copies(&s, "2026-12-16").contains(&pair("2026-12-12", "11")));
    // To a time before them all, such as when the battery of the clock is empty.
    s.save(&board("later"), "2000-01-01").unwrap();
    let now = copies(&s, "2000-01-01");
    assert_eq!(now.len(), 7);
    assert_eq!(now[0], pair("2000-01-01", "again"));
    assert!(now.contains(&pair("2026-12-16", "15")));
}

#[test]
fn a_date_from_a_clock_that_was_ahead_does_not_count_as_the_newest() {
    let (_dir, mut s) = setup();
    s.save(&board("One"), "2026-12-20").unwrap();
    s.save(&board("Two"), "2099-01-01").unwrap();
    s.save(&board("Three"), "2026-12-21").unwrap();
    fs::write(s.folder.join(MAIN), "x").unwrap();
    fs::write(s.folder.join(BACKUP), "x").unwrap();
    assert_eq!(
        s.load("2026-12-21").unwrap(),
        Loaded::FromCopy(board("Two"), "2026-12-21".into())
    );
}

#[test]
fn a_copy_that_can_not_be_made_never_stops_a_save() {
    let (_dir, mut s) = setup();
    s.save(&board("One"), "2026-12-20").unwrap();
    // Stands in for a full disk: a file is where the folder should be.
    let folder = s.folder.join("backups");
    fs::write(&folder, "").unwrap();
    s.save(&board("Two"), "2026-12-21").unwrap();
    assert_eq!(s.load(DAY).unwrap(), Loaded::Notes(board("Two")));
    // It is tried again as soon as there is room.
    fs::remove_file(&folder).unwrap();
    s.save(&board("Three"), "2026-12-21").unwrap();
    assert_eq!(copies(&s, DAY), [pair("2026-12-21", "Two")]);
}

#[test]
fn a_damaged_file_is_never_copied() {
    let (_dir, mut s) = setup();
    s.save(&board("One"), "2026-12-20").unwrap();
    fs::write(s.folder.join(MAIN), "{\"version\":1,").unwrap();
    s.save(&board("Two"), "2026-12-21").unwrap();
    assert_eq!(copies(&s, DAY), []);
    assert_eq!(
        fs::read_dir(s.folder.join("backups")).map_or(0, |d| d.count()),
        0
    );
}

#[test]
fn when_both_files_are_damaged_the_newest_good_copy_is_used() {
    let (_dir, mut s) = setup();
    for (title, day) in [
        ("One", "2026-12-20"),
        ("Two", "2026-12-21"),
        ("Three", "2026-12-22"),
    ] {
        s.save(&board(title), day).unwrap();
    }
    for name in [MAIN, BACKUP, "backups/notes-2026-12-22.json"] {
        fs::write(s.folder.join(name), "x").unwrap();
    }
    assert_eq!(
        s.load(DAY).unwrap(),
        Loaded::FromCopy(board("One"), "2026-12-21".into())
    );
    assert!(s.folder.join("damaged-1-notes.backup.json").exists());
    // Damaged copies are not offered.
    assert_eq!(copies(&s, DAY), [pair("2026-12-21", "One")]);
}

#[test]
fn going_back_to_a_day_can_itself_be_undone() {
    let (_dir, mut s) = setup();
    s.save(&board("Old"), "2026-12-20").unwrap();
    s.save(&board("New"), "2026-12-21").unwrap();
    let old = s.swap_for("notes-2026-12-21.json", DAY, "140509").unwrap();
    assert_eq!(old, board("Old"));
    s.save(&old, DAY).unwrap();
    let before = &s.copies(DAY)[0];
    assert_eq!(before.time.as_deref(), Some("140509"));
    let name = before.name.clone();
    assert_eq!(s.swap_for(&name, DAY, "140600").unwrap(), board("New"));
}

#[test]
fn only_files_that_the_app_made_can_be_opened_as_copies() {
    let (_dir, mut s) = setup();
    s.save(&board("One"), "2026-12-20").unwrap();
    s.save(&board("Two"), "2026-12-21").unwrap();
    for name in [
        "../notes.json",
        "notes-../../x.json",
        "notes-2026-12-2é.json",
        "copy.new.json",
        "",
    ] {
        assert!(s.swap_for(name, DAY, "140509").is_err(), "{name}");
    }
}

#[test]
fn removing_older_files_leaves_none_of_the_old_text() {
    let (_dir, mut s) = setup();
    s.save(&board("Secret"), "2026-12-20").unwrap();
    s.save(&board("Secret"), "2026-12-21").unwrap();
    s.swap_for("notes-2026-12-21.json", DAY, "140509").unwrap();
    fs::write(s.folder.join("damaged-1-notes.json"), "Secret").unwrap();
    fs::write(s.folder.join("desktop-report.txt"), "mine").unwrap();
    s.forget_older(&board("Kept"), DAY).unwrap();
    s.save(&board("Kept too"), DAY).unwrap();

    let mut folders = vec![s.folder.clone()];
    let mut seen = 0;
    while let Some(folder) = folders.pop() {
        for file in fs::read_dir(folder).unwrap() {
            let path = file.unwrap().path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            seen += 1;
            assert!(
                !fs::read_to_string(&path).unwrap().contains("Secret"),
                "{path:?}"
            );
        }
    }
    // The notes, their backup, and the file that is not about notes.
    assert_eq!(seen, 3);
    assert_eq!(s.load(DAY).unwrap(), Loaded::Notes(board("Kept too")));
}

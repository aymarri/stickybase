/// Everything that a page can ask for. The files in `capabilities` say which window may ask
/// for what, so a new command has to be added there too.
const COMMANDS: &[&str] = &[
    "load_note",
    "save_note",
    "new_note",
    "delete_note",
    "undo_delete",
    "close_note",
    "list_fonts",
    "nudge",
    "shrink_note",
    "drag_label",
    "see_through",
    "next_note",
    "open_help",
    "open_settings",
    "open_find",
    "open_link",
    "take_edits",
    "edit_done",
    "find_notes",
    "find_tick",
    "find_add",
    "find_go",
    "app_info",
    "open_page",
    "open_notes_folder",
    "save_report",
    "load_settings",
    "set_start_at_login",
    "set_new_notes",
    "set_find_keys",
    "use_copy",
    "forget_deleted",
    "set_phone",
    "set_note_on_phone",
    "choose_phone_folder",
    "remove_phone_copy",
    "check_for_updates",
    "install_update",
];

fn main() {
    let commands = tauri_build::AppManifest::new().commands(COMMANDS);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands))
        .expect("the build files could not be made");
}

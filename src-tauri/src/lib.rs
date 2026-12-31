mod clock;
mod commands;
mod desktop;
mod find;
mod info;
mod notes;
mod phone;
mod placement;
mod settings;
mod shortcut;
mod startup;
mod state;
mod storage;
mod tray;
mod update;
mod windows;

use state::App;
use tauri::{Manager, RunEvent};

pub fn run() {
    let app = tauri::Builder::default()
        // First, so that a second copy stops before it does anything else.
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            // Windows starts apps up to a minute after someone logs in. Whoever opened Stickybase
            // before that is already typing somewhere, so this must not take the keyboard.
            if !startup::is_at_login(&args) {
                // Starting it again is also the way to reach the notes by keyboard.
                windows::show_and_focus(app);
            }
        }))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(update::Updates::default())
        .manage(find::Edits::default())
        .manage(find::Rest::default())
        .manage(shortcut::Problem::default())
        .invoke_handler(tauri::generate_handler![
            commands::load_note,
            commands::save_note,
            commands::new_note,
            commands::delete_note,
            commands::undo_delete,
            commands::close_note,
            commands::list_fonts,
            commands::nudge,
            commands::shrink_note,
            commands::drag_label,
            commands::see_through,
            commands::next_note,
            commands::open_help,
            commands::open_settings,
            commands::open_find,
            commands::open_link,
            find::take_edits,
            find::edit_done,
            find::find_notes,
            find::find_tick,
            find::find_add,
            find::find_go,
            info::app_info,
            info::open_page,
            info::open_notes_folder,
            info::save_report,
            settings::load_settings,
            settings::set_start_at_login,
            settings::set_new_notes,
            shortcut::set_find_keys,
            settings::use_copy,
            settings::forget_deleted,
            phone::set_phone,
            phone::set_note_on_phone,
            phone::choose_phone_folder,
            phone::remove_phone_copy,
            update::check_for_updates,
            update::install_update,
        ])
        .on_window_event(windows::on_event)
        .setup(|app| {
            let handle = app.handle();
            app.manage(App::open(app.path().app_data_dir()?, handle.clone()));
            desktop::start(
                handle,
                desktop::Told {
                    screens_changed: windows::settle,
                    moved_by_person: windows::remember,
                    moved_otherwise: windows::moved_otherwise,
                    rescaled: windows::rescaled,
                },
            );
            startup::set_up(handle);
            tray::create(handle)?;
            // Before the notes, because the first one ever says which keys these are.
            shortcut::set_up(handle);
            windows::open_all(handle)?;
            // After the notes, because it asks them.
            phone::start(handle);
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Stickybase could not start");

    app.run(|app, event| match event {
        // Keep running in the tray when the last note is deleted.
        RunEvent::ExitRequested {
            code: None, api, ..
        } => api.prevent_exit(),
        RunEvent::Exit => drop(app.state::<App>().save()),
        _ => {}
    });
}

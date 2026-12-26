mod commands;
mod desktop;
mod notes;
mod placement;
mod startup;
mod state;
mod storage;
mod tray;
mod windows;

use state::App;
use tauri::{Manager, RunEvent};

pub fn run() {
    let app = tauri::Builder::default()
        // First, so that a second copy stops before it does anything else.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            windows::show_all(app);
        }))
        .invoke_handler(tauri::generate_handler![
            commands::load_note,
            commands::save_note,
            commands::new_note,
            commands::delete_note,
            commands::undo_delete,
            commands::close_note,
            commands::list_fonts,
        ])
        .on_window_event(windows::on_event)
        .setup(|app| {
            let handle = app.handle();
            app.manage(App::open(app.path().app_data_dir()?, handle.clone()));
            desktop::start(handle, windows::bring_back_unreachable);
            startup::set_up(handle);
            tray::create(handle)?;
            windows::open_all(handle)?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Stickybase could not start");

    app.run(|app, event| match event {
        // Keep running in the tray when the last note is deleted.
        RunEvent::ExitRequested {
            code: None, api, ..
        } => api.prevent_exit(),
        RunEvent::Exit => app.state::<App>().save_now(),
        _ => {}
    });
}

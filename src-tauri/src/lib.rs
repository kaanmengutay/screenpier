mod access;
mod audio;
mod capture;
mod i18n;
mod input;
mod peer;
mod preview;
mod server;
mod sessions;
mod tls;
mod tray;
mod update;
mod video;
mod viewer;

use sessions::Sessions;
use std::sync::Arc;
use tauri::{Manager, RunEvent, WindowEvent};

#[tauri::command]
fn set_language(lang: String, app: tauri::AppHandle) -> Result<(), String> {
    i18n::set_english(lang == "en");
    tray::relabel(&app).map_err(|e| e.to_string())
}

/// Frame rate chosen in the UI.
#[tauri::command]
fn set_frame_rate(fps: u32) {
    capture::set_fps(fps);
}

/// Phone toolbar style chosen in the UI.
#[tauri::command]
fn set_phone_bar(style: String) {
    viewer::set_bar(&style);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // A second launch exits and brings the hidden window forward.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            tray::show(app)
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(update::Found::default())
        .on_window_event(|window, event| {
            if let WindowEvent::Resized(_) = event {
                tray::follow_minimize(window);
            }
        })
        .setup(|app| {
            let registry = server::Registry::default();
            // Show approval requests even while the window is hidden.
            let handle = app.handle().clone();
            let on_request: server::Notify = Arc::new(move |quiet| {
                if quiet {
                    tray::alert(&handle);
                } else {
                    tray::show(&handle);
                }
            });
            audio::setup_silence(&app.path().app_data_dir()?);
            let server = server::start(registry.clone(), &app.path().app_data_dir()?, on_request)?;
            tray::create(app)?;
            app.manage(Sessions::new(server, registry));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            sessions::list_sources,
            sessions::source_thumbnail,
            sessions::create_session,
            sessions::stop_session,
            sessions::list_sessions,
            sessions::session_preview,
            sessions::decide_device,
            sessions::disconnect_device,
            sessions::unblock_device,
            sessions::permit_device,
            sessions::set_sound,
            tray::hide_window,
            sessions::get_settings,
            sessions::set_secure,
            set_language,
            set_frame_rate,
            set_phone_bar,
            update::check_update,
            update::install_update
        ])
        .build(tauri::generate_context!())
        .expect("error while running tauri application")
        .run(|_, event| {
            if let RunEvent::Exit = event {
                audio::restore_speakers();
            }
        });
}

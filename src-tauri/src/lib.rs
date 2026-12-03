//! Grab: a desktop app for yt-dlp.

mod aria2;
mod commands;
mod error;
mod info;
#[cfg(test)]
mod integration_tests;
mod options;
mod phantomjs;
mod process;
mod progress;
mod queue;
mod settings;
mod state;
mod tools;

use tauri::Manager;

use crate::queue::Queue;
use crate::settings::{load_json, Settings};
use crate::state::{AppState, Paths};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let default_download_dir = app
                .path()
                .download_dir()
                .or_else(|_| app.path().home_dir())
                .unwrap_or_else(|_| data_dir.clone());
            let paths = Paths {
                settings_file: data_dir.join("settings.json"),
                tools: tools::ToolDirs {
                    bin: data_dir.join("bin"),
                    links: data_dir.join("tools"),
                },
                licenses_dir: app
                    .path()
                    .resolve("licenses", tauri::path::BaseDirectory::Resource)
                    .ok(),
                default_download_dir,
            };
            let settings =
                load_json::<Settings>(&paths.settings_file).sanitized(&paths.default_download_dir);
            let queue = Queue::load(data_dir.join("history.json"));
            app.manage(AppState::new(paths, settings, queue));

            #[cfg(target_os = "macos")]
            if let Some(window) = app.get_webview_window("main") {
                use window_vibrancy::{apply_vibrancy, NSVisualEffectMaterial};
                let _ = apply_vibrancy(&window, NSVisualEffectMaterial::Sidebar, None, None);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::get_settings,
            commands::save_settings,
            commands::tools_status,
            commands::install_ytdlp,
            commands::check_ytdlp_update,
            commands::update_ytdlp,
            commands::install_ffmpeg,
            commands::fetch_info,
            commands::get_queue,
            commands::start_download,
            commands::cancel_download,
            commands::retry_download,
            commands::remove_download,
            commands::clear_downloads,
            commands::reveal_download,
            commands::open_download,
            commands::open_download_dir,
            commands::open_licenses,
            commands::install_phantomjs,
            commands::remove_phantomjs,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Grab");
}

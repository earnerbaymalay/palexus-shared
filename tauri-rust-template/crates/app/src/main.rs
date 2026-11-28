//! Tauri application entry point: plugins, state and command registration.

// Hide the extra console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::Manager;
use tauri_core::{commands, state::AppState};
use tauri_shared::{config::AppConfig, logging};

fn main() {
    logging::init_tracing();

    let config = match AppConfig::load() {
        Ok(config) => config,
        Err(e) => {
            tracing::error!("Failed to load configuration: {e}");
            std::process::exit(1);
        }
    };
    tracing::info!("Starting {}", config.app.name);

    let result = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .setup(move |app| {
            app.manage(AppState::new(config));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::greet,
            commands::get_config,
            commands::set_config,
            commands::system_info,
        ])
        .run(tauri::generate_context!());

    if let Err(e) = result {
        tracing::error!("Application error: {e}");
        std::process::exit(1);
    }
}

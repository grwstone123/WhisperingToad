mod crawler;
mod error;
mod extract;
mod issues;
mod models;
mod normalize;
mod storage;
mod tauri_commands;

pub use models::*;

use std::path::PathBuf;

use tauri::Manager;
use storage::Database;

pub struct AppState {
    db: Database
}

fn init_db_path(app_handle: &tauri::AppHandle) -> PathBuf {
    if let Some(path) = app_handle.path_resolver().app_data_dir() {
        return path.join("whisperingtoad.db");
    }

    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("whisperingtoad.db")
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let db = Database::new(init_db_path(&app.handle()));
            db.migrate()
                .map_err(|e| std::io::Error::other(format!("database migration failed: {e}")))?;
            app.manage(AppState { db });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            tauri_commands::create_project,
            tauri_commands::list_projects,
            tauri_commands::create_profile,
            tauri_commands::list_profiles,
            tauri_commands::update_profile,
            tauri_commands::get_profile,
            tauri_commands::start_run,
            tauri_commands::get_run_status,
            tauri_commands::list_pages,
            tauri_commands::list_issues,
            tauri_commands::export_csv
        ])
        .run(tauri::generate_context!())
        .expect("error while running WhisperingToad");
}

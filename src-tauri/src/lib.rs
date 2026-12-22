use std::fs::create_dir_all;
use reflect_store::{aspirations::SqliteAspirationRepo, db::{connect, migrate}, habits::SqliteHabitRepo};
use tauri::{Manager, async_runtime::block_on};
use commands::aspiration::{create_aspiration, list_aspirations, get_aspiration, update_aspiration, archive_aspiration, unarchive_aspiration, delete_aspiration};

pub mod error;
pub mod commands;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {

    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_data_dir()?;

            create_dir_all(&dir)?;

            let pool = block_on(connect(&dir.join("lifebuilder.db")))?;

            block_on(migrate(&pool))?;

            app.manage(SqliteAspirationRepo::new(pool.clone()));
            app.manage(SqliteHabitRepo::new(pool.clone()));

            Ok(())

        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            create_aspiration, list_aspirations, get_aspiration, update_aspiration, archive_aspiration, unarchive_aspiration, delete_aspiration
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

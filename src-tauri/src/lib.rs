mod constants;
pub mod database;
pub mod models;
pub mod schema;
pub mod commands;

use tauri::Manager;
use crate::{constants::DB_PATH, database::database::open_sqlite_pool};


#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .setup(|app| {
      let handle = app.handle();
      let _db_pool = open_sqlite_pool(constants::DB_PATH)?;
      handle.manage(DB_PATH.to_string());
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      commands::router::router
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}

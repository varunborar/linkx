
use crate::models::settings::{Setting, NewSetting};
use crate::database::settings;
use crate::database::database::open_sqlite_pool;
use tauri::Manager;

#[tauri::command(rename_all = "camelCase")]
pub fn create_setting(app: tauri::AppHandle, new_setting: NewSetting) -> anyhow::Result<Setting> {
    let mut conn = open_sqlite_pool(&app.state::<String>()
        .to_string())?.get()?;
    settings::create_setting(&mut conn, new_setting)
}

#[tauri::command(rename_all = "camelCase")]
pub fn update_setting(app: tauri::AppHandle, update_setting: crate::models::settings::UpdateSetting) -> anyhow::Result<Setting> {
    let mut conn = open_sqlite_pool(&app.state::<String>()
        .to_string())?.get()?;
    settings::update_setting(&mut conn, update_setting)
}

#[tauri::command(rename_all = "camelCase")]
pub fn delete_setting(app: tauri::AppHandle, delete_setting: crate::models::
    settings::DeleteSetting) -> anyhow::Result<usize> {
    let mut conn = open_sqlite_pool(&app.state::<String>()
        .to_string())?.get()?;
    settings::delete_setting(&mut conn, delete_setting)
}

#[tauri::command(rename_all = "camelCase")]
pub fn list_settings(app: tauri::AppHandle) -> anyhow::Result<Vec<Setting>> {
    let mut conn = open_sqlite_pool(&app.state::<String>()
        .to_string())?.get()?;
    settings::list_settings(&mut conn)
}

#[tauri::command(rename_all = "camelCase")]
pub fn search_setting(app: tauri::AppHandle, search_setting: crate::models::settings::SearchSetting) -> anyhow::Result<Option<Setting>> {
    let mut conn = open_sqlite_pool(&app.state::<String>()
        .to_string())?.get()?;
    settings::search_setting(&mut conn, search_setting)
}
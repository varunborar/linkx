use crate::models::link::{Link, NewLink, DeleteLink, Tag, NewTag, DeleteTag, LinkTag, NewLinkTag, DeleteLinkTag};
use crate::database::link;
use crate::database::database::open_sqlite_pool;
use tauri::Manager;

#[tauri::command(rename_all = "camelCase")]
pub fn create_link(app: tauri::AppHandle, new_link: NewLink) -> anyhow::Result<Link> {
    let mut conn = open_sqlite_pool(&app.state::<String>()
        .to_string())?.get()?;
    link::create_link(&mut conn, new_link)
}

#[tauri::command(rename_all = "camelCase")]
pub fn list_links(app: tauri::AppHandle) -> anyhow::Result<Vec<Link>> {
    let mut conn = open_sqlite_pool(&app.state::<String>()
        .to_string())?.get()?;
    link::list_links(&mut conn)
}

#[tauri::command(rename_all = "camelCase")]
pub fn delete_link(app: tauri::AppHandle, delete_link: DeleteLink) -> anyhow::Result<usize> {
    let mut conn = open_sqlite_pool(&app.state::<String>()
        .to_string())?.get()?;
    link::delete_link(&mut conn, delete_link)
}

#[tauri::command(rename_all = "camelCase")]
pub fn create_tag(app: tauri::AppHandle, new_tag: NewTag) -> anyhow::Result<Tag> {
    let mut conn = open_sqlite_pool(&app.state::<String>()
        .to_string())?.get()?;
    link::create_tag(&mut conn, new_tag)
}

#[tauri::command(rename_all = "camelCase")]
pub fn list_tags(app: tauri::AppHandle) -> anyhow::Result<Vec<Tag>> {
    let mut conn = open_sqlite_pool(&app.state::<String>()
        .to_string())?.get()?;
    link::list_tags(&mut conn)
}

#[tauri::command(rename_all = "camelCase")]
pub fn delete_tag(app: tauri::AppHandle, delete_tag: DeleteTag) -> anyhow::Result<usize> {
    let mut conn = open_sqlite_pool(&app.state::<String>()
        .to_string())?.get()?;
    link::delete_tag(&mut conn, delete_tag)
}

#[tauri::command(rename_all = "camelCase")]
pub fn create_link_tag(app: tauri::AppHandle, new_link_tag: NewLinkTag) -> anyhow::Result<LinkTag> {
    let mut conn = open_sqlite_pool(&app.state::<String>()
        .to_string())?.get()?;
    link::create_link_tag(&mut conn, new_link_tag)
}

#[tauri::command(rename_all = "camelCase")]
pub fn delete_link_tag(app: tauri::AppHandle, delete_link_tag: DeleteLinkTag) -> anyhow::Result<usize> {
    let mut conn = open_sqlite_pool(&app.state::<String>()
        .to_string())?.get()?;
    link::delete_link_tag(&mut conn, delete_link_tag)
}

#[tauri::command(rename_all = "camelCase")]
pub fn get_links_by_tags(app: tauri::AppHandle, tag_name: String) -> anyhow::Result<Vec<Link>> {
    let mut conn = open_sqlite_pool(&app.state::<String>()
        .to_string())?.get()?;
    link::get_links_by_tag(&mut conn, tag_name)
}

#[tauri::command(rename_all = "camelCase")]
pub fn get_tags_by_link(app: tauri::AppHandle, link_id: i32) -> anyhow::Result<Vec<Tag>> {
    let mut conn = open_sqlite_pool(&app.state::<String>()
        .to_string())?.get()?;
    link::get_tags_by_link(&mut conn, link_id)
}

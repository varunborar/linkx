use crate::constants;
use crate::commands::{settings, link};

#[tauri::command(rename_all = "camelCase")]
pub fn router(app: tauri::AppHandle, method: String) -> Result<serde_json::Value, String> {
    match method.as_str() {
        "settings.app.v1" => {
            let app_info = serde_json::json!({
                "name": constants::APP_NAME,
                "version": constants::VERSION,
            });
            Ok(app_info)
        }

        "settings.create.v1" => {
            let setting = settings::create_setting(app, serde_json::from_value(serde_json::json!({})).unwrap())
                .map_err(|e| e.to_string())?;
            Ok(serde_json::to_value(setting).map_err(|e| e.to_string())?)
        }

        "settings.update.v1" => {
            let setting = settings::update_setting(app, serde_json::from_value(serde_json::json!({})).unwrap())
                .map_err(|e| e.to_string())?;
            Ok(serde_json::to_value(setting).map_err(|e| e.to_string())?)
        }

        "settings.delete.v1" => {
            let result = settings::delete_setting(app, serde_json::from_value(serde_json::json!({})).unwrap())
                .map_err(|e| e.to_string())?;
            Ok(serde_json::to_value(result).map_err(|e| e.to_string())?)
        }

        "settings.list.v1" => {
            let settings_list = settings::list_settings(app)
                .map_err(|e| e.to_string())?;
            Ok(serde_json::to_value(settings_list).map_err(|e| e.to_string())?)
        }

        "settings.search.v1" => {
            let setting = settings::search_setting(app, serde_json::from_value(serde_json::json!({})).unwrap())
                .map_err(|e| e.to_string())?;
            Ok(serde_json::to_value(setting).map_err(|e| e.to_string())?)
        }

        "link.create.v1" => {
            let link = link::create_link(app, serde_json::from_value(serde_json::json!({})).unwrap())
                .map_err(|e| e.to_string())?;
            Ok(serde_json::to_value(link).map_err(|e| e.to_string())?)
        }

        "link.list.v1" => {
            let links = link::list_links(app)
                .map_err(|e| e.to_string())?;
            Ok(serde_json::to_value(links).map_err(|e| e.to_string())?)
        }

        "link.delete.v1" => {
            let result = link::delete_link(app, serde_json::from_value(serde_json::json!({})).unwrap())
                .map_err(|e| e.to_string())?;
            Ok(serde_json::to_value(result).map_err(|e| e.to_string())?)
        }

        "tag.create.v1" => {
            let tag = link::create_tag(app, serde_json::from_value(serde_json::json!({})).unwrap())
                .map_err(|e| e.to_string())?;
            Ok(serde_json::to_value(tag).map_err(|e| e.to_string())?)
        }

        "tag.list.v1" => {
            let tags = link::list_tags(app)
                .map_err(|e| e.to_string())?;
            Ok(serde_json::to_value(tags).map_err(|e| e.to_string())?)
        }

        "tag.delete.v1" => {
            let result = link::delete_tag(app, serde_json::from_value(serde_json::json!({})).unwrap())
                .map_err(|e| e.to_string())?;
            Ok(serde_json::to_value(result).map_err(|e| e.to_string())?)
        }

        "linkTag.create.v1" => {
            let link_tag = link::create_link_tag(app, serde_json::from_value(serde_json::json!({})).unwrap())
                .map_err(|e| e.to_string())?;
            Ok(serde_json::to_value(link_tag).map_err(|e| e.to_string())?)
        }

        "linkTag.delete.v1" => {
            let result = link::delete_link_tag(app, serde_json::from_value(serde_json::json!({})).unwrap())
                .map_err(|e| e.to_string())?;
            Ok(serde_json::to_value(result).map_err(|e| e.to_string())?)
        }

        "link.getByTag.v1" => {
            let links = link::get_links_by_tags(app, String::new())
                .map_err(|e| e.to_string())?;
            Ok(serde_json::to_value(links).map_err(|e| e.to_string())?)
        }

        "tag.getByLink.v1" => {
            let tags = link::get_tags_by_link(app, 0)
                .map_err(|e| e.to_string())?;
            Ok(serde_json::to_value(tags).map_err(|e| e.to_string())?)
        }

        _ => Err(format!("Unknown method: {}", method)),
    }
}
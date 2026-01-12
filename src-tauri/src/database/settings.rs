use diesel::prelude::*;

use crate::schema::settings;
use crate::models::settings::{Setting, NewSetting, UpdateSetting, DeleteSetting, SearchSetting};

pub fn create_setting(conn: &mut SqliteConnection, new_setting: NewSetting) -> anyhow::Result<Setting> {
    diesel::insert_into(settings::table)
        .values(&new_setting)
        .execute(conn)?;

    let created_setting = settings::table
        .filter(settings::key.eq(&new_setting.key))
        .select(Setting::as_select())
        .first::<Setting>(conn)?;
    
    Ok(created_setting)
}

pub fn update_setting(conn: &mut SqliteConnection, update_setting: UpdateSetting) -> anyhow::Result<Setting> {
    diesel::update(settings::table.filter(settings::key.eq(&update_setting.key)))
        .set(&update_setting)
        .execute(conn)?;

    let updated_setting = settings::table
        .filter(settings::key.eq(&update_setting.key))
        .select(Setting::as_select())
        .first::<Setting>(conn)?;
    
    Ok(updated_setting)
}

pub fn delete_setting(conn: &mut SqliteConnection, delete_setting: DeleteSetting) -> anyhow::Result<usize> {
    let count = diesel::delete(settings::table.filter(settings::key.eq(delete_setting.key))).execute(conn)?;
    Ok(count)
}

pub fn list_settings(conn: &mut SqliteConnection) -> anyhow::Result<Vec<Setting>> {
    let results = settings::table.select(Setting::as_select()).load::<Setting>(conn)?;
    Ok(results)
}

pub fn search_setting(conn: &mut SqliteConnection, search_setting: SearchSetting) -> anyhow::Result<Option<Setting>> {
    let result = settings::table
        .filter(settings::key.eq(search_setting.key))
        .select(Setting::as_select())
        .first::<Setting>(conn)
        .optional()?;
    Ok(result)
}
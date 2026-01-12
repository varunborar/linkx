use serde::{Deserialize, Serialize};
use diesel::prelude::*;

use crate::schema::settings;

#[derive(Debug, Clone, Queryable, Identifiable, Serialize, Deserialize, Selectable)]
#[diesel(table_name = settings)]
#[diesel(primary_key(key))]
pub struct Setting {
    pub key: Option<String>,
    pub value: Option<String>,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize, Selectable)]
#[diesel(table_name = settings)]
pub struct NewSetting {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, AsChangeset, Serialize, Deserialize, Selectable)]
#[diesel(table_name = settings)]
pub struct UpdateSetting {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, Queryable, Identifiable, Serialize, Deserialize, Selectable)]
#[diesel(table_name = settings)]
#[diesel(primary_key(key))]
pub struct DeleteSetting {
    pub key: String,
}

#[derive(Debug, Clone, Queryable, Identifiable, Serialize, Deserialize, Selectable)]
#[diesel(table_name = settings)]
#[diesel(primary_key(key))]
pub struct SearchSetting {
    pub key: String,
}
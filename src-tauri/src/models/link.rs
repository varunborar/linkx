use serde::{Deserialize, Serialize};
use diesel::prelude::*;

use crate::schema::{links, tags, link_tags};


#[derive(Debug, Clone, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = links)]
pub struct Link {
    pub id: Option<i32>,
    pub url: String,
    pub description: Option<String>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = links)]
pub struct NewLink {
    pub url: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = links)]
pub struct DeleteLink {
    pub id: i32,
}

#[derive(Debug, Clone, Queryable, Identifiable, Serialize, Deserialize)]
#[diesel(table_name = tags)]
pub struct Tag {
    pub id: Option<i32>,
    pub name: String,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = tags)]
pub struct NewTag {
    pub name: String,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = tags)]
pub struct DeleteTag {
    pub name: String,
}

#[derive(Debug, Clone, Queryable, Associations, Identifiable, Serialize, Deserialize)]
#[diesel(belongs_to(Link))]
#[diesel(belongs_to(Tag))]
#[diesel(table_name = link_tags)]
#[diesel(primary_key(link_id, tag_id))]
pub struct LinkTag {
    pub link_id: Option<i32>,
    pub tag_id: Option<i32>,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = link_tags)]
pub struct NewLinkTag {
    pub link_id: Option<i32>,
    pub tag_id: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteLinkTag {
    pub link_id: i32,
    pub tag_id: i32,
}

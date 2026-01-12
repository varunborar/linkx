use diesel::prelude::*;

use crate::schema::{links, tags, link_tags};
use crate::models::link::{NewLink, Link, DeleteLink, Tag, NewTag, DeleteTag, LinkTag, NewLinkTag, DeleteLinkTag};


pub fn create_link(conn: &mut SqliteConnection, new_link: NewLink) -> anyhow::Result<Link> {
    diesel::insert_into(links::table)
        .values(&new_link)
        .execute(conn)?;

    let link = links::table
        .filter(links::url.eq(new_link.url))
        .first::<Link>(conn)?;

    Ok(link)
}

pub fn list_links(conn: &mut SqliteConnection) -> anyhow::Result<Vec<Link>> {
    let results = links::table.load::<Link>(conn)?;
    Ok(results)
}

pub fn delete_link(conn: &mut SqliteConnection, delete_link: DeleteLink) -> anyhow::Result<usize> {
    let count = diesel::delete(links::table.filter(links::id.eq(delete_link.id))).execute(conn)?;
    Ok(count)
}

pub fn create_tag(conn: &mut SqliteConnection, new_tag: NewTag) -> anyhow::Result<Tag> {
    diesel::insert_into(crate::schema::tags::table)
        .values(&new_tag)
        .execute(conn)?;

    let tag = tags::table
        .filter(tags::name.eq(new_tag.name))
        .first::<Tag>(conn)?;

    Ok(tag)
}

pub fn list_tags(conn: &mut SqliteConnection) -> anyhow::Result<Vec<Tag>> {
    let results = crate::schema::tags::table.load::<Tag>(conn)?;
    Ok(results)
}

pub fn delete_tag(conn: &mut SqliteConnection, delete_tag: DeleteTag) -> anyhow::Result<usize> {
    let count = diesel::delete(crate::schema::tags::table.filter(crate::schema::tags::name.eq(delete_tag.name))).execute(conn)?;
    Ok(count)
}

pub fn create_link_tag(conn: &mut SqliteConnection, new_link_tag: NewLinkTag) -> anyhow::Result<LinkTag> {
    diesel::insert_into(crate::schema::link_tags::table)
        .values(&new_link_tag)
        .execute(conn)?;

    let link_tag = LinkTag {
        link_id: new_link_tag.link_id,
        tag_id: new_link_tag.tag_id,
    };

    Ok(link_tag)
}

pub fn delete_link_tag(conn: &mut SqliteConnection, delete_link_tag: DeleteLinkTag) -> anyhow::Result<usize> {
    let count = diesel::delete(
        crate::schema::link_tags::table
            .filter(crate::schema::link_tags::link_id.eq(delete_link_tag.link_id))
            .filter(crate::schema::link_tags::tag_id.eq(delete_link_tag.tag_id))
    ).execute(conn)?;

    // delete the tag if it is no longer associated with any links
    let associated_count: i64 = crate::schema::link_tags::table
        .filter(crate::schema::link_tags::tag_id.eq(delete_link_tag.tag_id))
        .count()
        .get_result(conn)?;
    if associated_count == 0 {
        diesel::delete(crate::schema::tags::table.filter(crate::schema::tags::id
            .eq(delete_link_tag.tag_id)))
            .execute(conn)?;
    }
    Ok(count)
}

pub fn get_links_by_tag(conn: &mut SqliteConnection, tag_name: String) -> anyhow::Result<Vec<Link>> {

    let results = links::table
        .inner_join(link_tags::table.on(links::id.eq(link_tags::link_id)))
        .inner_join(tags::table.on(link_tags::tag_id.eq(tags::id)))
        .filter(tags::name.eq(tag_name))
        .select(links::all_columns)
        .distinct()
        .load::<Link>(conn)?;

    Ok(results)
}

pub fn get_tags_by_link(conn: &mut SqliteConnection, link_id: i32) -> anyhow::Result<Vec<Tag>> {

    let results = tags::table
        .inner_join(link_tags::table.on(tags::id.eq(link_tags::tag_id)))
        .filter(link_tags::link_id.eq(link_id))
        .select(tags::all_columns)
        .load::<Tag>(conn)?;

    Ok(results)
}

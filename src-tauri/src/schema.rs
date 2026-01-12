// @generated automatically by Diesel CLI.

diesel::table! {
    link_tags (link_id, tag_id) {
        link_id -> Nullable<Integer>,
        tag_id -> Nullable<Integer>,
    }
}

diesel::table! {
    links (id) {
        id -> Nullable<Integer>,
        url -> Text,
        description -> Nullable<Text>,
        created_at -> Nullable<Timestamp>,
    }
}

diesel::table! {
    settings (key) {
        key -> Nullable<Text>,
        value -> Nullable<Text>,
    }
}

diesel::table! {
    tags (id) {
        id -> Nullable<Integer>,
        name -> Text,
    }
}

diesel::joinable!(link_tags -> links (link_id));
diesel::joinable!(link_tags -> tags (tag_id));

diesel::allow_tables_to_appear_in_same_query!(link_tags, links, settings, tags,);

diesel::table! {
    helo.users (id) {
        id -> Uuid,
        auth_user_id -> Text,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

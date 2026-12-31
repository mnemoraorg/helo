diesel::table! {
    helo.users (id) {
        id -> Uuid,
        auth_user_id -> Text,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    helo.email_mailboxes (id) {
        id -> Uuid,
        owner_user_id -> Uuid,
        email_address -> Text,
        history_id -> Nullable<Text>,
        last_synced_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    helo.email_threads (id) {
        id -> Uuid,
        mailbox_id -> Uuid,
        gmail_thread_id -> Text,
        subject -> Nullable<Text>,
        snippet -> Nullable<Text>,
        last_message_at -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    helo.email_messages (id) {
        id -> Uuid,
        thread_id -> Uuid,
        gmail_message_id -> Text,
        rfc_message_id -> Nullable<Text>,
        from_address -> Text,
        from_name -> Nullable<Text>,
        sent_at -> Timestamptz,
        snippet -> Nullable<Text>,
        body_text -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    helo.email_attachments (id) {
        id -> Uuid,
        message_id -> Uuid,
        gmail_attachment_id -> Text,
        filename -> Text,
        mime_type -> Text,
        size_bytes -> BigInt,
        object_key -> Nullable<Text>,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::joinable!(email_mailboxes -> users (owner_user_id));
diesel::joinable!(email_threads -> email_mailboxes (mailbox_id));
diesel::joinable!(email_messages -> email_threads (thread_id));
diesel::joinable!(email_attachments -> email_messages (message_id));

diesel::allow_tables_to_appear_in_same_query!(
    users,
    email_mailboxes,
    email_threads,
    email_messages,
    email_attachments
);

use chrono::{DateTime, Utc};
use diesel::prelude::*;
use uuid::Uuid;

use crate::db::schema::email_attachments;

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = email_attachments)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct AttachmentModel {
    pub id: Uuid,
    pub message_id: Uuid,
    pub gmail_attachment_id: String,
    pub filename: String,
    pub mime_type: String,
    pub size_bytes: i64,
    pub object_key: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = email_attachments)]
pub struct NewAttachmentModel<'a> {
    pub message_id: Uuid,
    pub gmail_attachment_id: &'a str,
    pub filename: &'a str,
    pub mime_type: &'a str,
    pub size_bytes: i64,
    pub object_key: Option<&'a str>,
}

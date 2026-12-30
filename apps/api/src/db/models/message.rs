use chrono::{DateTime, Utc};
use diesel::prelude::*;
use uuid::Uuid;

use crate::db::schema::email_messages;

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = email_messages)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct MessageModel {
    pub id: Uuid,
    pub thread_id: Uuid,
    pub gmail_message_id: String,
    pub rfc_message_id: Option<String>,
    pub from_address: String,
    pub from_name: Option<String>,
    pub sent_at: DateTime<Utc>,
    pub snippet: Option<String>,
    pub body_text: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = email_messages)]
pub struct NewMessageModel<'a> {
    pub thread_id: Uuid,
    pub gmail_message_id: &'a str,
    pub rfc_message_id: Option<&'a str>,
    pub from_address: &'a str,
    pub from_name: Option<&'a str>,
    pub sent_at: DateTime<Utc>,
    pub snippet: Option<&'a str>,
    pub body_text: Option<&'a str>,
}

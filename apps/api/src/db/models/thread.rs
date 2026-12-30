use chrono::{DateTime, Utc};
use diesel::prelude::*;
use uuid::Uuid;

use crate::db::schema::email_threads;

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = email_threads)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct ThreadModel {
    pub id: Uuid,
    pub mailbox_id: Uuid,
    pub gmail_thread_id: String,
    pub subject: Option<String>,
    pub snippet: Option<String>,
    pub last_message_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = email_threads)]
pub struct NewThreadModel<'a> {
    pub mailbox_id: Uuid,
    pub gmail_thread_id: &'a str,
    pub subject: Option<&'a str>,
    pub snippet: Option<&'a str>,
    pub last_message_at: Option<DateTime<Utc>>,
}

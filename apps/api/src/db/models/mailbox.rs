use chrono::{DateTime, Utc};
use diesel::prelude::*;
use uuid::Uuid;

use crate::db::schema::email_mailboxes;

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = email_mailboxes)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct MailboxModel {
    pub id: Uuid,
    pub owner_user_id: Uuid,
    pub email_address: String,
    pub history_id: Option<String>,
    pub last_synced_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = email_mailboxes)]
pub struct NewMailboxModel<'a> {
    pub owner_user_id: Uuid,
    pub email_address: &'a str,
}

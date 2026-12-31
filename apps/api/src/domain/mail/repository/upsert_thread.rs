use chrono::{DateTime, Utc};
use diesel::prelude::*;
use uuid::Uuid;

use crate::db::schema::email_threads;
use crate::error::AppError;

pub struct ThreadUpsert<'a> {
    pub mailbox_id: Uuid,
    pub gmail_thread_id: &'a str,
    pub subject: Option<&'a str>,
    pub snippet: Option<&'a str>,
    pub last_message_at: Option<DateTime<Utc>>,
}

pub fn upsert_thread(
    connection: &mut PgConnection,
    values: ThreadUpsert<'_>,
) -> Result<Uuid, AppError> {
    let id = diesel::insert_into(email_threads::table)
        .values((
            email_threads::mailbox_id.eq(values.mailbox_id),
            email_threads::gmail_thread_id.eq(values.gmail_thread_id),
            email_threads::subject.eq(values.subject),
            email_threads::snippet.eq(values.snippet),
            email_threads::last_message_at.eq(values.last_message_at),
        ))
        .on_conflict((email_threads::mailbox_id, email_threads::gmail_thread_id))
        .do_update()
        .set((
            email_threads::subject.eq(values.subject),
            email_threads::snippet.eq(values.snippet),
            email_threads::last_message_at.eq(values.last_message_at),
            email_threads::updated_at.eq(Utc::now()),
        ))
        .returning(email_threads::id)
        .get_result::<Uuid>(connection)?;

    Ok(id)
}

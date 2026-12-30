use chrono::{DateTime, Utc};
use diesel::prelude::*;
use uuid::Uuid;

use crate::db::schema::threads;
use crate::error::AppError;

pub struct ThreadUpsert<'a> {
    pub mailbox_id: Uuid,
    pub gmail_thread_id: &'a str,
    pub subject: Option<&'a str>,
    pub snippet: Option<&'a str>,
    pub last_message_at: Option<DateTime<Utc>>,
}

pub fn upsert_thread(connection: &mut PgConnection, values: ThreadUpsert<'_>) -> Result<Uuid, AppError> {
    let id = diesel::insert_into(threads::table)
        .values((
            threads::mailbox_id.eq(values.mailbox_id),
            threads::gmail_thread_id.eq(values.gmail_thread_id),
            threads::subject.eq(values.subject),
            threads::snippet.eq(values.snippet),
            threads::last_message_at.eq(values.last_message_at),
        ))
        .on_conflict((threads::mailbox_id, threads::gmail_thread_id))
        .do_update()
        .set((
            threads::subject.eq(values.subject),
            threads::snippet.eq(values.snippet),
            threads::last_message_at.eq(values.last_message_at),
            threads::updated_at.eq(Utc::now()),
        ))
        .returning(threads::id)
        .get_result::<Uuid>(connection)?;

    Ok(id)
}

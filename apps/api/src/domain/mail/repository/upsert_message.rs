use chrono::{DateTime, Utc};
use diesel::prelude::*;
use uuid::Uuid;

use crate::db::schema::messages;
use crate::error::AppError;

pub struct MessageUpsert<'a> {
    pub thread_id: Uuid,
    pub gmail_message_id: &'a str,
    pub rfc_message_id: Option<&'a str>,
    pub from_address: &'a str,
    pub from_name: Option<&'a str>,
    pub sent_at: DateTime<Utc>,
    pub snippet: Option<&'a str>,
    pub body_text: Option<&'a str>,
}

pub fn upsert_message(connection: &mut PgConnection, values: MessageUpsert<'_>) -> Result<Uuid, AppError> {
    let id = diesel::insert_into(messages::table)
        .values((
            messages::thread_id.eq(values.thread_id),
            messages::gmail_message_id.eq(values.gmail_message_id),
            messages::rfc_message_id.eq(values.rfc_message_id),
            messages::from_address.eq(values.from_address),
            messages::from_name.eq(values.from_name),
            messages::sent_at.eq(values.sent_at),
            messages::snippet.eq(values.snippet),
            messages::body_text.eq(values.body_text),
        ))
        .on_conflict((messages::thread_id, messages::gmail_message_id))
        .do_update()
        .set((
            messages::snippet.eq(values.snippet),
            messages::body_text.eq(values.body_text),
            messages::updated_at.eq(Utc::now()),
        ))
        .returning(messages::id)
        .get_result::<Uuid>(connection)?;

    Ok(id)
}

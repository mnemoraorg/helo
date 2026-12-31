use diesel::prelude::*;
use uuid::Uuid;

use crate::db::models::message::MessageModel;
use crate::db::schema::email_messages;
use crate::error::AppError;

pub fn get_all_messages_for_thread(
    connection: &mut PgConnection,
    thread_id: Uuid,
) -> Result<Vec<MessageModel>, AppError> {
    let messages = email_messages::table
        .filter(email_messages::thread_id.eq(thread_id))
        .order(email_messages::sent_at.asc())
        .select(MessageModel::as_select())
        .load::<MessageModel>(connection)?;

    Ok(messages)
}

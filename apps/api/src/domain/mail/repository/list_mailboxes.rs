use diesel::prelude::*;

use crate::db::schema::{mailboxes, users};
use crate::error::AppError;

#[derive(Debug, Clone)]
pub struct SyncableMailbox {
    pub id: uuid::Uuid,
    pub email_address: String,
    pub history_id: Option<String>,
    pub auth_user_id: String,
}

pub fn list_mailboxes(connection: &mut PgConnection) -> Result<Vec<SyncableMailbox>, AppError> {
    let rows = mailboxes::table
        .inner_join(users::table.on(mailboxes::owner_user_id.eq(users::id)))
        .select((
            mailboxes::id,
            mailboxes::email_address,
            mailboxes::history_id,
            users::auth_user_id,
        ))
        .load::<(uuid::Uuid, String, Option<String>, String)>(connection)?;

    Ok(rows
        .into_iter()
        .map(|(id, email_address, history_id, auth_user_id)| SyncableMailbox {
            id,
            email_address,
            history_id,
            auth_user_id,
        })
        .collect())
}

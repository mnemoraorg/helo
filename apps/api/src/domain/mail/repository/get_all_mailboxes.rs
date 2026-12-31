use diesel::prelude::*;

use crate::db::schema::{email_mailboxes, users};
use crate::error::AppError;

#[derive(Debug, Clone)]
pub struct SyncableMailbox {
    pub id: uuid::Uuid,
    pub email_address: String,
    pub history_id: Option<String>,
    pub auth_user_id: String,
}

pub fn get_all_mailboxes(connection: &mut PgConnection) -> Result<Vec<SyncableMailbox>, AppError> {
    let rows = email_mailboxes::table
        .inner_join(users::table.on(email_mailboxes::owner_user_id.eq(users::id)))
        .select((
            email_mailboxes::id,
            email_mailboxes::email_address,
            email_mailboxes::history_id,
            users::auth_user_id,
        ))
        .load::<(uuid::Uuid, String, Option<String>, String)>(connection)?;

    Ok(rows
        .into_iter()
        .map(
            |(id, email_address, history_id, auth_user_id)| SyncableMailbox {
                id,
                email_address,
                history_id,
                auth_user_id,
            },
        )
        .collect())
}

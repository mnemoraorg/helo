use diesel::prelude::*;

use crate::db::schema::{email_mailboxes, users};
use crate::domain::mail::repository::get_all_mailboxes::SyncableMailbox;
use crate::error::AppError;

pub fn get_mailbox_for_owner(
    connection: &mut PgConnection,
    owner_user_id: uuid::Uuid,
) -> Result<Option<SyncableMailbox>, AppError> {
    let row = email_mailboxes::table
        .inner_join(users::table.on(email_mailboxes::owner_user_id.eq(users::id)))
        .filter(email_mailboxes::owner_user_id.eq(owner_user_id))
        .select((
            email_mailboxes::id,
            email_mailboxes::email_address,
            email_mailboxes::history_id,
            users::auth_user_id,
        ))
        .first::<(uuid::Uuid, String, Option<String>, String)>(connection)
        .optional()?;

    Ok(row.map(
        |(id, email_address, history_id, auth_user_id)| SyncableMailbox {
            id,
            email_address,
            history_id,
            auth_user_id,
        },
    ))
}

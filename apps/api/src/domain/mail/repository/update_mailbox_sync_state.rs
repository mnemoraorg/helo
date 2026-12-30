use diesel::prelude::*;
use uuid::Uuid;

use crate::db::schema::email_mailboxes;
use crate::error::AppError;

pub fn update_mailbox_sync_state(
    connection: &mut PgConnection,
    mailbox_id: Uuid,
    history_id: &str,
    email_address: Option<&str>,
) -> Result<(), AppError> {
    match email_address {
        Some(address) => {
            diesel::update(email_mailboxes::table.find(mailbox_id))
                .set((
                    email_mailboxes::history_id.eq(history_id),
                    email_mailboxes::last_synced_at.eq(chrono::Utc::now()),
                    email_mailboxes::email_address.eq(address),
                    email_mailboxes::updated_at.eq(chrono::Utc::now()),
                ))
                .execute(connection)?;
        }
        None => {
            diesel::update(email_mailboxes::table.find(mailbox_id))
                .set((
                    email_mailboxes::history_id.eq(history_id),
                    email_mailboxes::last_synced_at.eq(chrono::Utc::now()),
                    email_mailboxes::updated_at.eq(chrono::Utc::now()),
                ))
                .execute(connection)?;
        }
    }

    Ok(())
}

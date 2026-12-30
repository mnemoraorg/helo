use diesel::prelude::*;
use uuid::Uuid;

use crate::db::schema::mailboxes;
use crate::error::AppError;

pub fn update_mailbox_sync_state(
    connection: &mut PgConnection,
    mailbox_id: Uuid,
    history_id: &str,
    email_address: Option<&str>,
) -> Result<(), AppError> {
    match email_address {
        Some(address) => {
            diesel::update(mailboxes::table.find(mailbox_id))
                .set((
                    mailboxes::history_id.eq(history_id),
                    mailboxes::last_synced_at.eq(chrono::Utc::now()),
                    mailboxes::email_address.eq(address),
                    mailboxes::updated_at.eq(chrono::Utc::now()),
                ))
                .execute(connection)?;
        }
        None => {
            diesel::update(mailboxes::table.find(mailbox_id))
                .set((
                    mailboxes::history_id.eq(history_id),
                    mailboxes::last_synced_at.eq(chrono::Utc::now()),
                    mailboxes::updated_at.eq(chrono::Utc::now()),
                ))
                .execute(connection)?;
        }
    }

    Ok(())
}

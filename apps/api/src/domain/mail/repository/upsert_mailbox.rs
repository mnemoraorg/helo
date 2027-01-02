use diesel::prelude::*;
use uuid::Uuid;

use crate::db::schema::email_mailboxes;
use crate::error::AppError;

pub fn upsert_mailbox(
    connection: &mut PgConnection,
    owner_user_id: Uuid,
    email_address: &str,
) -> Result<Uuid, AppError> {
    let id = diesel::insert_into(email_mailboxes::table)
        .values((
            email_mailboxes::owner_user_id.eq(owner_user_id),
            email_mailboxes::email_address.eq(email_address),
        ))
        .on_conflict(email_mailboxes::owner_user_id)
        .do_update()
        .set((
            email_mailboxes::email_address.eq(email_address),
            email_mailboxes::updated_at.eq(chrono::Utc::now()),
        ))
        .returning(email_mailboxes::id)
        .get_result::<Uuid>(connection)?;

    Ok(id)
}

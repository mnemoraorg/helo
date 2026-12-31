use diesel::prelude::*;
use uuid::Uuid;

use crate::db::models::thread::ThreadModel;
use crate::db::schema::{email_mailboxes, email_threads};
use crate::error::AppError;

pub fn get_thread_for_owner(
    connection: &mut PgConnection,
    owner_user_id: Uuid,
    thread_id: Uuid,
) -> Result<Option<ThreadModel>, AppError> {
    let thread = email_threads::table
        .inner_join(email_mailboxes::table)
        .filter(email_mailboxes::owner_user_id.eq(owner_user_id))
        .filter(email_threads::id.eq(thread_id))
        .select(ThreadModel::as_select())
        .first::<ThreadModel>(connection)
        .optional()?;

    Ok(thread)
}

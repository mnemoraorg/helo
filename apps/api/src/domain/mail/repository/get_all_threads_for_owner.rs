use diesel::prelude::*;
use uuid::Uuid;

use crate::db::models::thread::ThreadModel;
use crate::db::schema::{email_mailboxes, email_threads};
use crate::error::AppError;

pub fn get_all_threads_for_owner(
    connection: &mut PgConnection,
    owner_user_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<Vec<ThreadModel>, AppError> {
    let threads = email_threads::table
        .inner_join(email_mailboxes::table)
        .filter(email_mailboxes::owner_user_id.eq(owner_user_id))
        .order(email_threads::last_message_at.desc().nulls_last())
        .select(ThreadModel::as_select())
        .limit(limit)
        .offset(offset)
        .load::<ThreadModel>(connection)?;

    Ok(threads)
}

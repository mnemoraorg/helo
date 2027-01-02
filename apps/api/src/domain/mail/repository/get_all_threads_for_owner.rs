use diesel::prelude::*;
use uuid::Uuid;

use crate::db::models::thread::ThreadModel;
use crate::db::schema::{email_mailboxes, email_threads};
use crate::error::AppError;

pub fn get_all_threads_for_owner(
    connection: &mut PgConnection,
    owner_user_id: Uuid,
    limit: i64,
    cursor: Option<(chrono::DateTime<chrono::Utc>, Uuid)>,
) -> Result<Vec<ThreadModel>, AppError> {
    let mut query = email_threads::table
        .inner_join(email_mailboxes::table)
        .filter(email_mailboxes::owner_user_id.eq(owner_user_id))
        .order((
            email_threads::last_message_at.desc().nulls_last(),
            email_threads::id.desc(),
        ))
        .select(ThreadModel::as_select())
        .limit(limit)
        .into_boxed();

    if let Some((cursor_ts, cursor_id)) = cursor {
        query = query.filter(
            email_threads::last_message_at
                .lt(cursor_ts)
                .or(email_threads::last_message_at
                    .eq(cursor_ts)
                    .and(email_threads::id.lt(cursor_id))),
        );
    }

    let threads = query.load::<ThreadModel>(connection)?;

    Ok(threads)
}

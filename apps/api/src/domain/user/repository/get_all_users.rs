use diesel::prelude::*;

use crate::db::schema::users;
use crate::error::AppError;

#[derive(Debug, Clone)]
pub struct SyncableUser {
    pub id: uuid::Uuid,
    pub auth_user_id: String,
}

pub fn get_all_users(connection: &mut PgConnection) -> Result<Vec<SyncableUser>, AppError> {
    let rows = users::table
        .select((users::id, users::auth_user_id))
        .load::<(uuid::Uuid, String)>(connection)?;

    Ok(rows
        .into_iter()
        .map(|(id, auth_user_id)| SyncableUser { id, auth_user_id })
        .collect())
}

use diesel::prelude::*;

use crate::{
    db::{
        models::user::{NewUserModel, UserModel},
        schema::users,
    },
    domain::user::User,
    error::AppError,
};

pub fn find_or_create_by_auth_user_id(
    connection: &mut PgConnection,
    auth_user_id: &str,
) -> Result<User, AppError> {
    let inserted = diesel::insert_into(users::table)
        .values(&NewUserModel { auth_user_id })
        .on_conflict(users::auth_user_id)
        .do_nothing()
        .returning(UserModel::as_returning())
        .get_result(connection)
        .optional()?;

    let model = match inserted {
        Some(model) => model,
        None => users::table
            .filter(users::auth_user_id.eq(auth_user_id))
            .select(UserModel::as_select())
            .first(connection)?,
    };

    Ok(User::from(model))
}

use diesel::prelude::*;
use uuid::Uuid;

use crate::db::schema::email_attachments;
use crate::error::AppError;

pub fn update_attachment_object_key(
    connection: &mut PgConnection,
    attachment_id: Uuid,
    object_key: &str,
) -> Result<(), AppError> {
    diesel::update(email_attachments::table.find(attachment_id))
        .set((
            email_attachments::object_key.eq(object_key),
            email_attachments::updated_at.eq(chrono::Utc::now()),
        ))
        .execute(connection)?;

    Ok(())
}

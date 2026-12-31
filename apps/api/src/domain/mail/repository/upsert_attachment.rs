use chrono::Utc;
use diesel::prelude::*;
use uuid::Uuid;

use crate::db::schema::email_attachments;
use crate::error::AppError;

pub struct AttachmentUpsert<'a> {
    pub message_id: Uuid,
    pub gmail_attachment_id: &'a str,
    pub filename: &'a str,
    pub mime_type: &'a str,
    pub size_bytes: i64,
}

pub fn upsert_attachment(
    connection: &mut PgConnection,
    values: AttachmentUpsert<'_>,
) -> Result<(Uuid, Option<String>), AppError> {
    let row = diesel::insert_into(email_attachments::table)
        .values((
            email_attachments::message_id.eq(values.message_id),
            email_attachments::gmail_attachment_id.eq(values.gmail_attachment_id),
            email_attachments::filename.eq(values.filename),
            email_attachments::mime_type.eq(values.mime_type),
            email_attachments::size_bytes.eq(values.size_bytes),
        ))
        .on_conflict((
            email_attachments::message_id,
            email_attachments::gmail_attachment_id,
        ))
        .do_update()
        .set((
            email_attachments::filename.eq(values.filename),
            email_attachments::mime_type.eq(values.mime_type),
            email_attachments::size_bytes.eq(values.size_bytes),
            email_attachments::updated_at.eq(Utc::now()),
        ))
        .returning((email_attachments::id, email_attachments::object_key))
        .get_result::<(Uuid, Option<String>)>(connection)?;

    Ok(row)
}

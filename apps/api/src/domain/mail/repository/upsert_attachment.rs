use chrono::Utc;
use diesel::prelude::*;
use uuid::Uuid;

use crate::db::schema::attachments;
use crate::error::AppError;

pub struct AttachmentUpsert<'a> {
    pub message_id: Uuid,
    pub gmail_attachment_id: &'a str,
    pub filename: &'a str,
    pub mime_type: &'a str,
    pub size_bytes: i64,
}

pub fn upsert_attachment(connection: &mut PgConnection, values: AttachmentUpsert<'_>) -> Result<(Uuid, Option<String>), AppError> {
    let row = diesel::insert_into(attachments::table)
        .values((
            attachments::message_id.eq(values.message_id),
            attachments::gmail_attachment_id.eq(values.gmail_attachment_id),
            attachments::filename.eq(values.filename),
            attachments::mime_type.eq(values.mime_type),
            attachments::size_bytes.eq(values.size_bytes),
        ))
        .on_conflict((attachments::message_id, attachments::gmail_attachment_id))
        .do_update()
        .set((
            attachments::filename.eq(values.filename),
            attachments::mime_type.eq(values.mime_type),
            attachments::size_bytes.eq(values.size_bytes),
            attachments::updated_at.eq(Utc::now()),
        ))
        .returning((attachments::id, attachments::object_key))
        .get_result::<(Uuid, Option<String>)>(connection)?;

    Ok(row)
}

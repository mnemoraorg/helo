use std::collections::HashMap;

use diesel::prelude::*;
use uuid::Uuid;

use crate::db::models::attachment::AttachmentModel;
use crate::db::schema::email_attachments;
use crate::error::AppError;

pub fn get_all_attachments_for_messages(
    connection: &mut PgConnection,
    message_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<AttachmentModel>>, AppError> {
    let rows = email_attachments::table
        .filter(email_attachments::message_id.eq_any(message_ids))
        .select(AttachmentModel::as_select())
        .load::<AttachmentModel>(connection)?;

    let mut attachments: HashMap<Uuid, Vec<AttachmentModel>> = HashMap::new();
    for attachment in rows {
        attachments
            .entry(attachment.message_id)
            .or_default()
            .push(attachment);
    }

    Ok(attachments)
}

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::error::AppError;

pub fn encode_cursor(last_message_at: DateTime<Utc>, id: Uuid) -> String {
    format!("{}_{}", last_message_at.timestamp_millis(), id)
}

pub fn decode_cursor(cursor: &str) -> Result<(DateTime<Utc>, Uuid), AppError> {
    let (millis, id) = cursor.split_once('_').ok_or(AppError::BadRequest)?;
    let millis: i64 = millis.parse().map_err(|_| AppError::BadRequest)?;
    let timestamp = DateTime::from_timestamp_millis(millis).ok_or(AppError::BadRequest)?;
    let id = Uuid::parse_str(id).map_err(|_| AppError::BadRequest)?;
    Ok((timestamp, id))
}

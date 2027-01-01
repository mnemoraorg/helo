use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::error::AppError;

/// Encodes a keyset cursor as an opaque string. Clients treat it as
/// unreadable; the format is deliberately simple — millis since epoch
/// and the tiebreak uuid, joined by a separator neither part contains.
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

use std::collections::HashMap;

use diesel::prelude::*;
use uuid::Uuid;

use crate::db::schema::email_messages;
use crate::error::AppError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadParticipant {
    pub address: String,
    pub name: Option<String>,
}

/// Distinct senders per thread, ordered by first appearance in the thread's
/// history. Threads with no messages simply have no participants.
pub fn get_all_thread_participants(
    connection: &mut PgConnection,
    thread_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<ThreadParticipant>>, AppError> {
    let rows = email_messages::table
        .filter(email_messages::thread_id.eq_any(thread_ids))
        .order((email_messages::thread_id, email_messages::sent_at))
        .select((
            email_messages::thread_id,
            email_messages::from_address,
            email_messages::from_name,
        ))
        .load::<(Uuid, String, Option<String>)>(connection)?;

    let mut participants: HashMap<Uuid, Vec<ThreadParticipant>> = HashMap::new();
    for (thread_id, address, name) in rows {
        let entry = participants.entry(thread_id).or_default();
        if !entry
            .iter()
            .any(|participant| participant.address == address)
        {
            entry.push(ThreadParticipant { address, name });
        }
    }

    Ok(participants)
}

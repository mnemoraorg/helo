use serde::Serialize;

use crate::db::models::attachment::AttachmentModel;
use crate::db::models::message::MessageModel;
use crate::db::models::thread::ThreadModel;
use crate::domain::mail::repository::get_all_thread_participants::ThreadParticipant;

#[derive(Debug, Serialize)]
pub struct ParticipantResponse {
    pub address: String,
    pub name: Option<String>,
}

impl From<ThreadParticipant> for ParticipantResponse {
    fn from(participant: ThreadParticipant) -> Self {
        Self {
            address: participant.address,
            name: participant.name,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ConversationSummaryResponse {
    pub id: String,
    pub subject: Option<String>,
    pub snippet: Option<String>,
    pub last_message_at: Option<String>,
    pub participants: Vec<ParticipantResponse>,
}

#[derive(Debug, Serialize)]
pub struct ConversationListResponse {
    pub conversations: Vec<ConversationSummaryResponse>,
}

#[derive(Debug, Serialize)]
pub struct AttachmentResponse {
    pub filename: String,
    pub mime_type: String,
    pub size_bytes: i64,
}

impl From<AttachmentModel> for AttachmentResponse {
    fn from(attachment: AttachmentModel) -> Self {
        Self {
            filename: attachment.filename,
            mime_type: attachment.mime_type,
            size_bytes: attachment.size_bytes,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct MessageResponse {
    pub id: String,
    pub from_address: String,
    pub from_name: Option<String>,
    pub sent_at: String,
    pub body_text: Option<String>,
    pub attachments: Vec<AttachmentResponse>,
}

#[derive(Debug, Serialize)]
pub struct ConversationDetailResponse {
    pub id: String,
    pub subject: Option<String>,
    pub messages: Vec<MessageResponse>,
}

pub fn summarize(
    thread: ThreadModel,
    participants: Vec<ThreadParticipant>,
) -> ConversationSummaryResponse {
    ConversationSummaryResponse {
        id: thread.id.to_string(),
        subject: thread.subject,
        snippet: thread.snippet,
        last_message_at: thread.last_message_at.map(|at| at.to_rfc3339()),
        participants: participants
            .into_iter()
            .map(ParticipantResponse::from)
            .collect(),
    }
}

pub fn detail(
    thread: ThreadModel,
    messages: Vec<(MessageModel, Vec<AttachmentModel>)>,
) -> ConversationDetailResponse {
    ConversationDetailResponse {
        id: thread.id.to_string(),
        subject: thread.subject,
        messages: messages
            .into_iter()
            .map(|(message, attachments)| MessageResponse {
                id: message.id.to_string(),
                from_address: message.from_address,
                from_name: message.from_name,
                sent_at: message.sent_at.to_rfc3339(),
                body_text: message.body_text,
                attachments: attachments
                    .into_iter()
                    .map(AttachmentResponse::from)
                    .collect(),
            })
            .collect(),
    }
}

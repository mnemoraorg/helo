export interface Participant {
  address: string
  name: string | null
}

export interface ConversationSummary {
  id: string
  subject: string | null
  snippet: string | null
  last_message_at: string | null
  participants: Participant[]
}

export interface ConversationListResponse {
  conversations: ConversationSummary[]
}

export interface AttachmentMeta {
  filename: string
  mime_type: string
  size_bytes: number
}

export interface Message {
  id: string
  from_address: string
  from_name: string | null
  sent_at: string
  body_text: string | null
  attachments: AttachmentMeta[]
}

export interface ConversationDetail {
  id: string
  subject: string | null
  messages: Message[]
}

import type { PaginationMeta } from "@/api/client"

export interface Participant {
  address: string
  name: string | null
}

export interface ThreadSummary {
  id: string
  subject: string | null
  snippet: string | null
  last_message_at: string | null
  participants: Participant[]
}

export interface ThreadListResponse {
  threads: ThreadSummary[]
  pagination: PaginationMeta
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

export interface ThreadDetail {
  id: string
  subject: string | null
  messages: Message[]
}

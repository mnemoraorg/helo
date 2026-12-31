import { requestJson } from "@/api/client"

import type { ConversationDetail } from "./_types"

export async function getConversation(id: string): Promise<ConversationDetail> {
  return requestJson<ConversationDetail>(`/api/v1/conversations/${encodeURIComponent(id)}`)
}

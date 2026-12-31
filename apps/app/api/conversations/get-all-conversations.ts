import { requestJson } from "@/api/client"

import type { ConversationListResponse } from "./_types"

export async function getAllConversations(): Promise<ConversationListResponse> {
  return requestJson<ConversationListResponse>("/api/v1/conversations")
}

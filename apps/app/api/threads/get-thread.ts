import { requestJson } from "@/api/client"

import type { ThreadDetail } from "./_types"

export async function getThread(id: string): Promise<ThreadDetail> {
  const envelope = await requestJson<ThreadDetail>(`/api/v1/threads/${encodeURIComponent(id)}`)
  return envelope.data
}

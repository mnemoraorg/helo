import { requestJson } from "@/api/client"

import type { ThreadDetail } from "./_types"

export async function getThread(id: string): Promise<ThreadDetail> {
  return requestJson<ThreadDetail>(`/api/v1/threads/${encodeURIComponent(id)}`)
}

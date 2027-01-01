import { requestJson } from "@/api/client"

import type { ThreadListResponse, ThreadSummary } from "./_types"

export async function getAllThreads(cursor?: string): Promise<ThreadListResponse> {
  const params = new URLSearchParams()
  if (cursor) {
    params.set("cursor", cursor)
  }
  const query = params.size > 0 ? `?${params.toString()}` : ""
  const envelope = await requestJson<ThreadSummary[]>(`/api/v1/threads${query}`)
  return {
    threads: envelope.data,
    pagination: envelope.pagination as ThreadListResponse["pagination"],
  }
}

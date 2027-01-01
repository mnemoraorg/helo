import { requestJson } from "@/api/client"

import type { ThreadListResponse } from "./_types"

export async function getAllThreads(): Promise<ThreadListResponse> {
  return requestJson<ThreadListResponse>("/api/v1/threads")
}

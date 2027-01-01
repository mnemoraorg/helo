import { requestJson } from "@/api/client"

import type { SyncStatus } from "./_types"

export async function getSyncStatus(): Promise<SyncStatus> {
  const envelope = await requestJson<SyncStatus>("/api/v1/sync")
  return envelope.data
}

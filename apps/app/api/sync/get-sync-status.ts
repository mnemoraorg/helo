import { requestJson } from "@/api/client"

import type { SyncStatus } from "./_types"

export async function getSyncStatus(): Promise<SyncStatus> {
  return requestJson<SyncStatus>("/api/v1/sync")
}

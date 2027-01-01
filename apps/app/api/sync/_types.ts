export type SyncState = "never_synced" | "syncing" | "idle"

export interface SyncStatus {
  state: SyncState
  threads_synced?: number
  threads_total?: number
  last_synced_at?: string
}

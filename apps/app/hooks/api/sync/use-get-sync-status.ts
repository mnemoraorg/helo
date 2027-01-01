import { useQuery } from "@tanstack/react-query"

import { getSyncStatus } from "@/api/sync/_index"

export const getSyncStatusQueryKey = ["sync"] as const

export function useGetSyncStatus() {
  return useQuery({
    queryKey: getSyncStatusQueryKey,
    queryFn: getSyncStatus,
    // Poll briskly only while a backfill is in flight; idle sync state
    // barely moves, so it revalidates on a slow cadence instead.
    refetchInterval: (query) => (query.state.data?.state === "syncing" ? 2500 : 30000),
  })
}

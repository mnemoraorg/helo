import { useQuery } from "@tanstack/react-query"

import { getSyncStatus } from "@/api/sync/_index"

export const getSyncStatusQueryKey = ["sync"] as const

export function useGetSyncStatus() {
  return useQuery({
    queryKey: getSyncStatusQueryKey,
    queryFn: getSyncStatus,
    refetchInterval: (query) => (query.state.data?.state === "syncing" ? 2500 : 30000),
  })
}

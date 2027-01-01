import { useMutation, useQueryClient } from "@tanstack/react-query"

import { syncNow } from "@/api/sync/_index"

import { getSyncStatusQueryKey } from "./use-get-sync-status"

export function useSyncNow() {
  const queryClient = useQueryClient()
  return useMutation({
    mutationFn: syncNow,
    onSettled: () => queryClient.invalidateQueries({ queryKey: getSyncStatusQueryKey }),
  })
}

import { useQuery } from "@tanstack/react-query"

import { getAllThreads } from "@/api/threads/_index"

export const getAllThreadsQueryKey = ["threads"] as const

export function useGetAllThreads(refetchInterval?: number) {
  return useQuery({
    queryKey: getAllThreadsQueryKey,
    queryFn: getAllThreads,
    refetchInterval,
  })
}

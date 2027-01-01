import { useQuery } from "@tanstack/react-query"

import { getAllThreads } from "@/api/threads/_index"

export const getAllThreadsQueryKey = ["threads"] as const

export function useGetAllThreads() {
  return useQuery({
    queryKey: getAllThreadsQueryKey,
    queryFn: getAllThreads,
  })
}

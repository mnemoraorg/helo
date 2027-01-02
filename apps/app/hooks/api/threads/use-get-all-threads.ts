import { useInfiniteQuery } from "@tanstack/react-query"

import { getAllThreads } from "@/api/threads/_index"

export const getAllThreadsQueryKey = ["threads"] as const

export function useGetAllThreads(refetchInterval?: number) {
  return useInfiniteQuery({
    queryKey: getAllThreadsQueryKey,
    queryFn: ({ pageParam }) => getAllThreads(pageParam),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: (lastPage) =>
      lastPage.pagination.has_next ? lastPage.pagination.next_cursor : undefined,
    refetchInterval,
  })
}

import { useInfiniteQuery } from "@tanstack/react-query"

import { getAllThreads } from "@/api/threads/_index"

export const getAllThreadsQueryKey = ["threads"] as const

/**
 * Binds getAllThreads as an infinite query — the endpoint paginates by
 * keyset cursor, and the inbox is a stream the user scrolls rather than
 * a document they traverse by page number. The operation-hook-key mirror
 * is unchanged; the pagination mechanism is the hook's own business.
 */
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

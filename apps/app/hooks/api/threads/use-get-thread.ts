import { useQuery } from "@tanstack/react-query"

import { getThread } from "@/api/threads/_index"

export const getThreadQueryKey = (id: string) => ["threads", id] as const

export function useGetThread(id: string) {
  return useQuery({
    queryKey: getThreadQueryKey(id),
    queryFn: () => getThread(id),
  })
}

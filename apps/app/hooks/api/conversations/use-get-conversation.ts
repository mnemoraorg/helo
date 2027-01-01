import { useQuery } from "@tanstack/react-query"

import { getConversation } from "@/api/conversations/_index"

export const getConversationQueryKey = (id: string) => ["conversations", id] as const

export function useGetConversation(id: string) {
  return useQuery({
    queryKey: getConversationQueryKey(id),
    queryFn: () => getConversation(id),
  })
}

import { useQuery } from "@tanstack/react-query"

import { getConversation } from "@/api/conversations/_index"

export const conversationQueryKey = (id: string) => ["conversations", id] as const

export function useConversation(id: string) {
  return useQuery({
    queryKey: conversationQueryKey(id),
    queryFn: () => getConversation(id),
  })
}

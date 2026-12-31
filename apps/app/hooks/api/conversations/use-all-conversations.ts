import { useQuery } from "@tanstack/react-query"

import { getAllConversations } from "@/api/conversations/_index"

export const allConversationsQueryKey = ["conversations"] as const

export function useAllConversations() {
  return useQuery({
    queryKey: allConversationsQueryKey,
    queryFn: getAllConversations,
  })
}

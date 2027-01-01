import { useQuery } from "@tanstack/react-query"

import { getAllConversations } from "@/api/conversations/_index"

export const getAllConversationsQueryKey = ["conversations"] as const

export function useGetAllConversations() {
  return useQuery({
    queryKey: getAllConversationsQueryKey,
    queryFn: getAllConversations,
  })
}

"use client"

import type * as React from "react"
import Link from "next/link"
import { usePathname } from "next/navigation"

import { useQueryClient } from "@tanstack/react-query"
import { IconRefresh } from "@tabler/icons-react"

import { Avatar } from "@repo/ui-w/shared/avatar/avatar"
import { AvatarFallback } from "@repo/ui-w/shared/avatar/avatar-fallback"
import { Button } from "@repo/ui-w/shared/button/button"

import type { ConversationSummary } from "@/api/conversations/_index"
import {
  getAllConversationsQueryKey,
  useGetAllConversations,
} from "@/hooks/api/conversations/_index"
import { relativeTime } from "@/lib/time"

function correspondentOf(conversation: ConversationSummary): string {
  const first = conversation.participants[0]
  if (!first) return "Unknown sender"
  return first.name ?? first.address
}

function initialOf(conversation: ConversationSummary): string {
  const first = conversation.participants[0]
  const basis = first?.name ?? first?.address ?? "?"
  return basis.trim().charAt(0).toUpperCase() || "?"
}

function formatSnippet(snippet: string): string {
  // Gmail snippets carry trailing whitespace and newlines that render
  // as invisible content; collapsing keeps the visible text honest.
  // Google's own trailing ellipsis stays — it is the natural
  // truncation signal, and no CSS-generated one may join it.
  return snippet.replace(/\s+/g, " ").trim()
}

export function ConversationListPane(): React.ReactElement {
  const pathname = usePathname()
  const queryClient = useQueryClient()
  const query = useGetAllConversations()

  return (
    <div className="flex min-h-0 min-w-0 flex-1 flex-col">
      <div className="border-border flex h-12 shrink-0 items-center border-b px-4">
        <span className="text-sm font-medium">Inbox</span>
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label="Refresh inbox"
          className="ml-auto"
          onClick={() => queryClient.invalidateQueries({ queryKey: getAllConversationsQueryKey })}
        >
          <IconRefresh
            aria-hidden
            className={
              query.isRefetching ? "animate-spin [animation-direction:reverse]" : undefined
            }
          />
        </Button>
      </div>
      <div className="min-h-0 flex-1 overflow-x-clip overflow-y-auto">
        {query.isPending && <p className="text-muted-foreground p-4 text-sm">Loading…</p>}

        {query.isError && (
          <p className="text-destructive p-4 text-sm">
            Could not load conversations: {query.error.message}
          </p>
        )}

        {query.isSuccess && query.data.conversations.length === 0 && (
          <p className="text-muted-foreground p-4 text-sm">
            No conversations yet. Once mail syncs in, it will appear here.
          </p>
        )}

        {query.isSuccess &&
          query.data.conversations.map((conversation) => {
            const href = `/conversations/${conversation.id}`
            const active = pathname === href
            return (
              <Link
                href={href}
                key={conversation.id}
                aria-current={active ? "page" : undefined}
                className={`border-border flex items-start gap-3 border-b p-4 text-sm leading-tight transition-colors last:border-b-0 ${
                  active
                    ? "bg-sidebar-accent text-sidebar-accent-foreground"
                    : "hover:bg-sidebar-accent/60"
                }`}
              >
                <Avatar className="size-8 shrink-0">
                  <AvatarFallback className="text-xs">{initialOf(conversation)}</AvatarFallback>
                </Avatar>
                <div className="flex min-w-0 flex-1 flex-col items-start gap-1">
                  <div className="flex w-full items-center gap-2">
                    <span className="truncate">{correspondentOf(conversation)}</span>
                    <span className="text-muted-foreground ml-auto shrink-0 text-xs">
                      {relativeTime(conversation.last_message_at)}
                    </span>
                  </div>
                  <span className="w-full truncate font-medium">
                    {conversation.subject ?? "(no subject)"}
                  </span>
                  {conversation.snippet && (
                    <span className="text-muted-foreground max-h-8 w-full overflow-hidden text-xs leading-4">
                      {formatSnippet(conversation.snippet)}
                    </span>
                  )}
                </div>
              </Link>
            )
          })}
      </div>
    </div>
  )
}

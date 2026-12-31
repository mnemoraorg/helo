"use client"

import type * as React from "react"
import { useEffect, useState } from "react"
import Link from "next/link"
import { usePathname } from "next/navigation"

import { Avatar } from "@repo/ui-w/shared/avatar/avatar"
import { AvatarFallback } from "@repo/ui-w/shared/avatar/avatar-fallback"

import { fetchConversations, type ConversationSummary } from "@/lib/api"
import { relativeTime } from "@/lib/time"

type ListState =
  | { status: "loading" }
  | { status: "error"; message: string }
  | { status: "ok"; conversations: ConversationSummary[] }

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

export function ConversationListPane(): React.ReactElement {
  const pathname = usePathname()
  const [list, setList] = useState<ListState>({ status: "loading" })

  useEffect(() => {
    let cancelled = false
    fetchConversations()
      .then((body) => {
        if (!cancelled) {
          setList({ status: "ok", conversations: body.conversations })
        }
      })
      .catch((error: unknown) => {
        if (!cancelled) {
          setList({
            status: "error",
            message: error instanceof Error ? error.message : "Failed to load",
          })
        }
      })
    return () => {
      cancelled = true
    }
  }, [])

  return (
    <div className="flex min-h-0 min-w-0 flex-1 flex-col">
      <div className="border-border flex h-12 shrink-0 items-center border-b px-4">
        <span className="text-sm font-medium">Inbox</span>
      </div>
      <div className="min-h-0 flex-1 overflow-x-hidden overflow-y-auto">
        {list.status === "loading" && <p className="text-muted-foreground p-4 text-sm">Loading…</p>}

        {list.status === "error" && (
          <p className="text-destructive p-4 text-sm">
            Could not load conversations: {list.message}
          </p>
        )}

        {list.status === "ok" && list.conversations.length === 0 && (
          <p className="text-muted-foreground p-4 text-sm">
            No conversations yet. Once mail syncs in, it will appear here.
          </p>
        )}

        {list.status === "ok" &&
          list.conversations.map((conversation) => {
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
                    <span className="text-muted-foreground line-clamp-2 w-full text-xs whitespace-break-spaces">
                      {conversation.snippet}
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

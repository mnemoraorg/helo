"use client"

import type * as React from "react"
import Link from "next/link"
import { usePathname } from "next/navigation"

import { Avatar } from "@repo/ui-w/shared/avatar/avatar"
import { AvatarFallback } from "@repo/ui-w/shared/avatar/avatar-fallback"

import type { ThreadSummary } from "@/api/threads/_index"
import { RefreshThreadsButton } from "@/components/pages/threads/_button/refresh-threads-button"
import { useGetAllThreads } from "@/hooks/api/threads/_index"
import { relativeTime } from "@/lib/time"

function correspondentOf(thread: ThreadSummary): string {
  const first = thread.participants[0]
  if (!first) return "Unknown sender"
  return first.name ?? first.address
}

function initialOf(thread: ThreadSummary): string {
  const first = thread.participants[0]
  const basis = first?.name ?? first?.address ?? "?"
  return basis.trim().charAt(0).toUpperCase() || "?"
}

function formatSnippet(snippet: string): string {
  return snippet.replace(/\s+/g, " ").trim()
}

export function ThreadListPane(): React.ReactElement {
  const pathname = usePathname()
  const query = useGetAllThreads()

  return (
    <div className="flex min-h-0 min-w-0 flex-1 flex-col">
      <div className="border-border flex h-12 shrink-0 items-center justify-between border-b px-4">
        <span className="text-sm font-medium">Threads</span>
        <RefreshThreadsButton />
      </div>
      <div className="min-h-0 flex-1 overflow-x-clip overflow-y-auto">
        {query.isPending && <p className="text-muted-foreground p-4 text-sm">Loading…</p>}

        {query.isError && (
          <p className="text-destructive p-4 text-sm">
            Could not load threads: {query.error.message}
          </p>
        )}

        {query.isSuccess && query.data.threads.length === 0 && (
          <p className="text-muted-foreground p-4 text-sm">
            No threads yet. Once mail syncs in, it will appear here.
          </p>
        )}

        {query.isSuccess &&
          query.data.threads.map((thread) => {
            const href = `/threads/${thread.id}`
            const active = pathname === href
            return (
              <Link
                href={href}
                key={thread.id}
                aria-current={active ? "page" : undefined}
                className={`border-border flex items-start gap-3 border-b p-4 text-sm leading-tight transition-colors last:border-b-0 ${
                  active
                    ? "bg-sidebar-accent text-sidebar-accent-foreground"
                    : "hover:bg-sidebar-accent/60"
                }`}
              >
                <Avatar className="size-8 shrink-0">
                  <AvatarFallback className="text-xs">{initialOf(thread)}</AvatarFallback>
                </Avatar>
                <div className="flex min-w-0 flex-1 flex-col items-start gap-1">
                  <div className="flex w-full items-center gap-2">
                    <span className="truncate">{correspondentOf(thread)}</span>
                    <span className="text-muted-foreground ml-auto shrink-0 text-xs">
                      {relativeTime(thread.last_message_at)}
                    </span>
                  </div>
                  <span className="w-full truncate font-medium">
                    {thread.subject ?? "(no subject)"}
                  </span>
                  {thread.snippet && (
                    <span className="text-muted-foreground max-h-8 w-full overflow-hidden text-xs leading-4">
                      {formatSnippet(thread.snippet)}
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

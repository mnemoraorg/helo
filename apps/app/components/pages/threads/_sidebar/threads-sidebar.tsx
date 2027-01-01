"use client"

import type * as React from "react"

import { ThreadCard } from "@/components/pages/threads/_card/thread-card"
import { RefreshThreadsButton } from "@/components/pages/threads/_sidebar/_button/refresh-threads-button"
import { useGetAllThreads } from "@/hooks/api/threads/_index"

export function ThreadsSidebar(): React.ReactElement {
  const query = useGetAllThreads()

  return (
    <div className="flex min-h-0 min-w-0 flex-1 flex-col">
      <div className="border-border flex h-12 shrink-0 items-center justify-between border-b px-4">
        <span className="text-sm font-medium">Threads</span>
        <RefreshThreadsButton />
      </div>
      <div className="min-h-0 flex-1 overflow-x-clip overflow-y-auto">
        {query.isPending && (
          <p className="text-muted-foreground flex h-full items-center justify-center p-4 text-center text-sm">
            Loading…
          </p>
        )}

        {query.isError && (
          <p className="text-destructive flex h-full items-center justify-center p-4 text-center text-sm">
            Could not load threads: {query.error.message}
          </p>
        )}

        {query.isSuccess && query.data.threads.length === 0 && (
          <p className="text-muted-foreground flex h-full items-center justify-center p-4 text-center text-sm">
            No threads yet. Once mail syncs in, it will appear here.
          </p>
        )}

        {query.isSuccess &&
          query.data.threads.map((thread) => <ThreadCard key={thread.id} thread={thread} />)}
      </div>
    </div>
  )
}

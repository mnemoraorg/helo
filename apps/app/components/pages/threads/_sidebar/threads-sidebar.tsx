"use client"

import * as React from "react"

import { ThreadCard } from "@/components/pages/threads/_card/thread-card"
import { RefreshThreadsButton } from "@/components/pages/threads/_sidebar/_button/refresh-threads-button"
import { SyncProgress } from "@/components/pages/threads/_sidebar/_progress/sync-progress"
import { useGetSyncStatus, useSyncNow } from "@/hooks/api/sync/_index"
import { useGetAllThreads } from "@/hooks/api/threads/_index"

export function ThreadsSidebar(): React.ReactElement {
  const statusQuery = useGetSyncStatus()
  const syncing = statusQuery.data?.state === "syncing"
  const query = useGetAllThreads(syncing ? 2500 : undefined)
  const syncNow = useSyncNow()
  const kickedRef = React.useRef(false)

  React.useEffect(() => {
    if (kickedRef.current) {
      return
    }
    if (
      query.isSuccess &&
      query.data.threads.length === 0 &&
      statusQuery.data?.state === "never_synced"
    ) {
      kickedRef.current = true
      syncNow.mutate()
    }
  }, [query.isSuccess, query.data, statusQuery.data?.state, syncNow])

  const empty = query.isSuccess && query.data.threads.length === 0
  const emptyCopy =
    statusQuery.data?.state === "idle"
      ? "No threads yet. Once mail syncs in, it will appear here."
      : "Bringing in your mail…"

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

        {empty && (
          <p className="text-muted-foreground flex h-full items-center justify-center p-4 text-center text-sm">
            {emptyCopy}
          </p>
        )}

        {query.isSuccess &&
          query.data.threads.map((thread) => <ThreadCard key={thread.id} thread={thread} />)}
      </div>
      {syncing && (
        <div className="border-border flex h-12 shrink-0 items-center gap-3 border-t px-4">
          <SyncProgress
            synced={statusQuery.data?.threads_synced ?? 0}
            total={statusQuery.data?.threads_total ?? 0}
          />
        </div>
      )}
    </div>
  )
}

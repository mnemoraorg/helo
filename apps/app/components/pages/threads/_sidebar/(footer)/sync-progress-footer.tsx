"use client"

import type * as React from "react"

import { Progress } from "@repo/ui-w/shared/progress/progress"

import { useGetSyncStatus } from "@/hooks/api/sync/_index"

export function SyncProgressFooter(): React.ReactElement | null {
  const statusQuery = useGetSyncStatus()
  const status = statusQuery.data

  if (status?.state !== "syncing") {
    return null
  }

  const synced = status.threads_synced ?? 0
  const total = status.threads_total ?? 0
  const percent = total > 0 ? Math.min(100, Math.round((synced / total) * 100)) : 0

  return (
    <div className="border-border flex h-12 shrink-0 items-center gap-3 border-t px-4">
      <Progress value={percent} className="min-w-0 flex-1" />
      <span className="text-muted-foreground shrink-0 text-xs tabular-nums">
        {synced.toLocaleString()} / {total.toLocaleString()}
      </span>
    </div>
  )
}

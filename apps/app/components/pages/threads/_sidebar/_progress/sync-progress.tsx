import type * as React from "react"

import { Progress } from "@repo/ui-w/shared/progress/progress"

interface SyncProgressProps {
  synced: number
  total: number
}

export function SyncProgress({ synced, total }: SyncProgressProps): React.ReactElement {
  const percent = total > 0 ? Math.min(100, Math.round((synced / total) * 100)) : 0

  return (
    <>
      <Progress value={percent} className="min-w-0 flex-1" />
      <span className="text-muted-foreground shrink-0 text-xs tabular-nums">
        {synced.toLocaleString()} / {total.toLocaleString()}
      </span>
    </>
  )
}

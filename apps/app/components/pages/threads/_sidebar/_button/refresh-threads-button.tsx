"use client"

import type * as React from "react"

import { useQueryClient } from "@tanstack/react-query"
import { IconRefresh } from "@tabler/icons-react"

import { Button } from "@repo/ui-w/shared/button/button"

import { getAllThreadsQueryKey, useGetAllThreads } from "@/hooks/api/threads/_index"

export function RefreshThreadsButton(): React.ReactElement {
  const queryClient = useQueryClient()
  const query = useGetAllThreads()

  return (
    <Button
      variant="ghost"
      size="icon-sm"
      aria-label="Refresh threads"
      onClick={() => queryClient.invalidateQueries({ queryKey: getAllThreadsQueryKey })}
    >
      <IconRefresh
        aria-hidden
        className={query.isRefetching ? "animate-spin [animation-direction:reverse]" : undefined}
      />
    </Button>
  )
}

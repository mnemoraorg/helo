"use client"

import type * as React from "react"
import { useParams } from "next/navigation"

import { Card } from "@repo/ui-w/shared/card/card"

import { useGetConversation } from "@/hooks/api/conversations/_index"
import { fullTime } from "@/lib/time"

function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
}

export function ConversationDetail(): React.ReactElement {
  const params = useParams<{ id: string }>()
  const query = useGetConversation(params.id)

  return (
    <>
      {query.isPending && (
        <p className="text-muted-foreground mt-8 text-sm">Loading conversation…</p>
      )}

      {query.isError && (
        <p className="text-destructive mt-8 text-sm">
          Could not load conversation: {query.error.message}
        </p>
      )}

      {query.isSuccess && (
        <>
          <h1 className="mt-4 text-xl font-medium tracking-tight">
            {query.data.subject ?? "(no subject)"}
          </h1>
          <ul className="mt-6 space-y-4">
            {query.data.messages.map((message) => (
              <Card key={message.id} render={<li />} className="rounded-lg p-4">
                <div className="flex items-baseline justify-between gap-4">
                  <span className="text-sm font-medium">
                    {message.from_name ?? message.from_address}
                    {message.from_name && (
                      <span className="text-muted-foreground ml-2 text-xs font-normal">
                        {message.from_address}
                      </span>
                    )}
                  </span>
                  <span className="text-muted-foreground shrink-0 text-xs">
                    {fullTime(message.sent_at)}
                  </span>
                </div>
                <p className="mt-3 text-sm whitespace-pre-wrap">
                  {message.body_text ?? "(no plain-text body)"}
                </p>
                {message.attachments.length > 0 && (
                  <ul className="mt-3 flex flex-wrap gap-2">
                    {message.attachments.map((attachment) => (
                      <li
                        key={`${message.id}-${attachment.filename}`}
                        className="border-border bg-muted text-muted-foreground rounded border px-2 py-1 text-xs"
                      >
                        {attachment.filename} · {formatSize(attachment.size_bytes)}
                      </li>
                    ))}
                  </ul>
                )}
              </Card>
            ))}
          </ul>
        </>
      )}
    </>
  )
}

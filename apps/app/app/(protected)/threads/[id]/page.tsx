"use client"

import type { JSX } from "react"
import { useParams } from "next/navigation"

import { MessageCard } from "@/components/pages/threads/(id)/_card/message-card"
import { useGetThread } from "@/hooks/api/threads/_index"

export default function ThreadPage(): JSX.Element {
  const params = useParams<{ id: string }>()
  const query = useGetThread(params.id)

  return (
    <main className="min-h-0 flex-1 overflow-y-auto">
      <div className="mx-auto max-w-3xl p-6">
        {query.isPending && <p className="text-muted-foreground mt-8 text-sm">Loading thread…</p>}

        {query.isError && (
          <p className="text-destructive mt-8 text-sm">
            Could not load thread: {query.error.message}
          </p>
        )}

        {query.isSuccess && (
          <>
            <h1 className="mt-4 text-xl font-medium tracking-tight">
              {query.data.subject ?? "(no subject)"}
            </h1>
            <ul className="mt-6 space-y-4">
              {query.data.messages.map((message) => (
                <MessageCard key={message.id} message={message} />
              ))}
            </ul>
          </>
        )}
      </div>
    </main>
  )
}

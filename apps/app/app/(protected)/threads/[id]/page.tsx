import type { JSX } from "react"

import { ThreadDetail } from "@/components/pages/thread/_detail/thread-detail"

export default function ConversationPage(): JSX.Element {
  return (
    <main className="min-h-0 flex-1 overflow-y-auto">
      <div className="mx-auto max-w-3xl px-6 py-8">
        <ThreadDetail />
      </div>
    </main>
  )
}

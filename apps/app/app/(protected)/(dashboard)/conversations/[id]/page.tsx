import type { JSX } from "react"

import { ConversationDetail } from "@/components/pages/conversation/_detail/conversation-detail"

export default function ConversationPage(): JSX.Element {
  return (
    <main className="min-h-0 flex-1 overflow-y-auto">
      <div className="mx-auto max-w-3xl px-6 py-8">
        <ConversationDetail />
      </div>
    </main>
  )
}

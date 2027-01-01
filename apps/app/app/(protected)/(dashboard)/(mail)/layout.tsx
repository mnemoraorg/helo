import type { JSX, ReactNode } from "react"

import { ConversationListPane } from "@/components/pages/conversation/_sidebar/conversation-list-pane"

export default function MailLayout({ children }: Readonly<{ children: ReactNode }>): JSX.Element {
  return (
    <>
      <div className="border-border bg-sidebar text-sidebar-foreground flex w-80 shrink-0 flex-col border-r">
        <ConversationListPane />
      </div>
      <div className="flex min-w-0 flex-1 flex-col">{children}</div>
    </>
  )
}

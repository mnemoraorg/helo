import type { JSX, ReactNode } from "react"

import { ThreadListPane } from "@/components/pages/threads/_sidebar/thread-list-pane"

export default function ThreadsLayout({
  children,
}: Readonly<{ children: ReactNode }>): JSX.Element {
  return (
    <>
      <div className="border-border bg-sidebar text-sidebar-foreground flex w-80 shrink-0 flex-col border-r">
        <ThreadListPane />
      </div>
      <div className="flex min-w-0 flex-1 flex-col">{children}</div>
    </>
  )
}

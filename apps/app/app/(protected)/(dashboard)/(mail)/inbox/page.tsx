import type { Metadata } from "next"
import type { JSX } from "react"

export const metadata: Metadata = {
  title: "Inbox",
}

export default function InboxPage(): JSX.Element {
  return (
    <main className="flex flex-1 items-center justify-center p-8">
      <p className="text-muted-foreground text-sm">Select a conversation to read.</p>
    </main>
  )
}

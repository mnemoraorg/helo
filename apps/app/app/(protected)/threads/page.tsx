import type { Metadata } from "next"
import type { JSX } from "react"

export const metadata: Metadata = {
  title: "Threads",
}

export default function ThreadsPage(): JSX.Element {
  return (
    <main className="flex flex-1 items-center justify-center p-8">
      <p className="text-muted-foreground text-sm">Select a thread to read.</p>
    </main>
  )
}

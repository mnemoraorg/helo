import type { Metadata } from "next"
import type { JSX } from "react"

export const metadata: Metadata = {
  title: "Overview",
}

export default function OverviewPage(): JSX.Element {
  return (
    <main className="flex flex-1 items-center justify-center p-8">
      <p className="text-muted-foreground max-w-sm text-center text-sm">
        Nothing to summarize yet. As conversations flow in, this page will surface what needs your
        attention.
      </p>
    </main>
  )
}

import type { JSX, ReactNode } from "react"

import { AppRail } from "@/components/shared/_sidebar/app-rail"
import { SessionGate } from "@/components/shared/_utils/session-gate"

export default function ProtectedLayout({
  children,
}: Readonly<{ children: ReactNode }>): JSX.Element {
  return (
    <SessionGate>
      <div className="flex h-svh overflow-hidden">
        <AppRail />
        <div className="flex min-w-0 flex-1">{children}</div>
      </div>
    </SessionGate>
  )
}

import type { JSX, ReactNode } from "react"

import { AppRail } from "@/components/shared/_sidebar/app-rail"

export default function DashboardLayout({
  children,
}: Readonly<{ children: ReactNode }>): JSX.Element {
  return (
    <div className="flex h-svh overflow-hidden">
      <AppRail />
      <div className="flex min-w-0 flex-1">{children}</div>
    </div>
  )
}

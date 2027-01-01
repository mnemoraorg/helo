"use client"

import type * as React from "react"
import Link from "next/link"

import { mainMenuItems } from "@/data/menu/main-menu"

import { AppLogo } from "@/components/shared/_sidebar/app-logo"
import { MainMenu } from "@/components/shared/_sidebar/_menu/main-menu"
import { UserMenu } from "@/components/shared/_sidebar/_menu/user-menu"

export function AppRail(): React.ReactElement {
  return (
    <div className="border-border bg-sidebar text-sidebar-foreground flex w-12 shrink-0 flex-col items-center border-r py-2">
      <Link href="/" aria-label="Helo home" className="mb-2">
        <AppLogo />
      </Link>
      <MainMenu items={mainMenuItems} />
      <UserMenu />
    </div>
  )
}

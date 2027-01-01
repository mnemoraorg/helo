"use client"

import type * as React from "react"
import Link from "next/link"
import { usePathname } from "next/navigation"

import type { MainMenuItem } from "@/data/menu/main-menu"
import { isPathActive } from "@/lib/menu/is-path-active"

export function MainMenu({ items }: Readonly<{ items: MainMenuItem[] }>): React.ReactElement {
  const pathname = usePathname()

  return (
    <nav aria-label="Primary" className="flex flex-1 flex-col items-center gap-1">
      {items.map((item) => {
        const active =
          !item.disabled &&
          (isPathActive(pathname, item.path, item.exact) ||
            (item.activeFor ?? []).some((path) => isPathActive(pathname, path)))
        const Icon = item.icon

        if (item.disabled) {
          return (
            <span
              key={item.title}
              aria-disabled="true"
              title={`${item.title} — not yet`}
              className="text-muted-foreground/50 flex size-8 cursor-not-allowed items-center justify-center rounded-lg"
            >
              <Icon className="size-4" aria-hidden />
            </span>
          )
        }

        return (
          <Link
            key={item.title}
            href={item.path}
            prefetch={false}
            aria-current={active ? "page" : undefined}
            title={item.title}
            className={`flex size-8 items-center justify-center rounded-lg transition-colors ${
              active
                ? "bg-sidebar-accent text-sidebar-accent-foreground"
                : "text-muted-foreground hover:bg-sidebar-accent/60 hover:text-sidebar-accent-foreground"
            }`}
          >
            <Icon className="size-4" aria-hidden />
          </Link>
        )
      })}
    </nav>
  )
}

import { IconInbox, IconPencil, IconSend, IconTarget, type TablerIcon } from "@tabler/icons-react"

export type MainMenuItem = {
  title: string
  path: string
  icon: TablerIcon
  exact?: boolean
  disabled?: boolean
  activeFor?: string[]
}

export const mainMenuItems: MainMenuItem[] = [
  { title: "Overview", path: "/", icon: IconTarget, exact: true },
  { title: "Inbox", path: "/inbox", icon: IconInbox, activeFor: ["/conversations"] },
  { title: "Drafts", path: "/drafts", icon: IconPencil, disabled: true },
  { title: "Sent", path: "/sent", icon: IconSend, disabled: true },
]

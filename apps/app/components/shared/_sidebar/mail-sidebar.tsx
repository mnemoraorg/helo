"use client";

import type * as React from "react";
import Link from "next/link";

import {
  IconInbox,
  IconPencil,
  IconSend,
} from "@tabler/icons-react";

import { AppLogo } from "@/components/shared/_sidebar/app-logo";
import { ConversationListPane } from "@/components/shared/_sidebar/conversation-list-pane";
import { UserMenu } from "@/components/shared/_sidebar/_menu/user-menu";

const upcomingItems = [
  { title: "Drafts", icon: IconPencil },
  { title: "Sent", icon: IconSend },
];

export function MailSidebar(): React.ReactElement {
  return (
    <div className="flex h-svh shrink-0 border-r border-border bg-sidebar text-sidebar-foreground">
      <div className="flex w-12 flex-col items-center border-r border-border py-2">
        <Link href="/" aria-label="Helo inbox" className="mb-2">
          <AppLogo />
        </Link>
        <nav aria-label="Mailbox" className="flex flex-1 flex-col items-center gap-1">
          <span
            aria-current="page"
            title="Inbox"
            className="flex size-8 items-center justify-center rounded-lg bg-sidebar-accent text-sidebar-accent-foreground"
          >
            <IconInbox className="size-4" />
          </span>
          {upcomingItems.map((item) => (
            <span
              key={item.title}
              aria-disabled="true"
              title={`${item.title} — not yet`}
              className="flex size-8 cursor-not-allowed items-center justify-center rounded-lg text-muted-foreground/50"
            >
              <item.icon className="size-4" />
            </span>
          ))}
        </nav>
        <UserMenu />
      </div>
      <div className="flex w-80 flex-col">
        <ConversationListPane />
      </div>
    </div>
  );
}

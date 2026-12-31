"use client";

import type * as React from "react";
import { useEffect, useState } from "react";
import Link from "next/link";
import { usePathname } from "next/navigation";

import {
  fetchConversations,
  type ConversationSummary,
} from "@/lib/api";
import { relativeTime } from "@/lib/time";

type ListState =
  | { status: "loading" }
  | { status: "error"; message: string }
  | { status: "ok"; conversations: ConversationSummary[] };

function correspondentOf(conversation: ConversationSummary): string {
  const first = conversation.participants[0];
  if (!first) return "Unknown sender";
  return first.name ?? first.address;
}

export function ConversationListPane(): React.ReactElement {
  const pathname = usePathname();
  const [list, setList] = useState<ListState>({ status: "loading" });

  useEffect(() => {
    let cancelled = false;
    fetchConversations()
      .then((body) => {
        if (!cancelled) {
          setList({ status: "ok", conversations: body.conversations });
        }
      })
      .catch((error: unknown) => {
        if (!cancelled) {
          setList({
            status: "error",
            message: error instanceof Error ? error.message : "Failed to load",
          });
        }
      });
    return () => {
      cancelled = true;
    };
  }, []);

  return (
    <div className="flex min-w-0 flex-1 flex-col">
      <div className="flex h-12 shrink-0 items-center border-b border-border px-4">
        <span className="text-sm font-medium">Inbox</span>
      </div>
      <div className="flex-1 overflow-y-auto">
        {list.status === "loading" && (
          <p className="p-4 text-sm text-muted-foreground">Loading…</p>
        )}

        {list.status === "error" && (
          <p className="p-4 text-sm text-destructive">
            Could not load conversations: {list.message}
          </p>
        )}

        {list.status === "ok" && list.conversations.length === 0 && (
          <p className="p-4 text-sm text-muted-foreground">
            No conversations yet. Once mail syncs in, it will appear here.
          </p>
        )}

        {list.status === "ok" &&
          list.conversations.map((conversation) => {
            const href = `/conversations/${conversation.id}`;
            const active = pathname === href;
            return (
              <Link
                href={href}
                key={conversation.id}
                aria-current={active ? "page" : undefined}
                className={`flex flex-col items-start gap-1 border-b border-border p-4 text-sm leading-tight transition-colors last:border-b-0 ${
                  active
                    ? "bg-sidebar-accent text-sidebar-accent-foreground"
                    : "hover:bg-sidebar-accent/60"
                }`}
              >
                <div className="flex w-full items-center gap-2">
                  <span className="truncate">{correspondentOf(conversation)}</span>
                  <span className="ml-auto shrink-0 text-xs text-muted-foreground">
                    {relativeTime(conversation.last_message_at)}
                  </span>
                </div>
                <span className="truncate font-medium">
                  {conversation.subject ?? "(no subject)"}
                </span>
                {conversation.snippet && (
                  <span className="line-clamp-2 text-xs whitespace-break-spaces text-muted-foreground">
                    {conversation.snippet}
                  </span>
                )}
              </Link>
            );
          })}
      </div>
    </div>
  );
}

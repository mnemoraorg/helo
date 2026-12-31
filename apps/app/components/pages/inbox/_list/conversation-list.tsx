"use client";

import type * as React from "react";
import { useEffect, useState } from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";

import { signOut } from "@/api/auth/client";
import {
  fetchConversations,
  type ConversationSummary,
} from "@/lib/api";
import { relativeTime } from "@/lib/time";

type ListState =
  | { status: "loading" }
  | { status: "error"; message: string }
  | { status: "ok"; conversations: ConversationSummary[] };

function participantLabel(conversation: ConversationSummary): string {
  return conversation.participants
    .map((participant) => participant.name ?? participant.address)
    .join(", ");
}

export function ConversationList(): React.ReactElement {
  const router = useRouter();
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
    <>
      <div className="flex items-center justify-between">
        <h1 className="text-xl font-medium tracking-tight">Inbox</h1>
        <button
          type="button"
          onClick={() => void signOut().then(() => router.replace("/login"))}
          className="text-sm text-muted-foreground underline underline-offset-4"
        >
          Sign out
        </button>
      </div>

      {list.status === "loading" && (
        <p className="mt-8 text-sm text-muted-foreground">Loading conversations…</p>
      )}

      {list.status === "error" && (
        <p className="mt-8 text-sm text-destructive">
          Could not load conversations: {list.message}
        </p>
      )}

      {list.status === "ok" && list.conversations.length === 0 && (
        <p className="mt-8 text-sm text-muted-foreground">
          No conversations yet. Once mail syncs in, it will appear here.
        </p>
      )}

      {list.status === "ok" && list.conversations.length > 0 && (
        <ul className="mt-6 divide-y divide-border rounded-lg border border-border bg-card">
          {list.conversations.map((conversation) => (
            <li key={conversation.id}>
              <Link
                href={`/conversations/${conversation.id}`}
                className="block px-4 py-3 transition-colors hover:bg-accent"
              >
                <div className="flex items-baseline justify-between gap-4">
                  <span className="truncate text-sm font-medium">
                    {conversation.subject ?? "(no subject)"}
                  </span>
                  <span className="shrink-0 text-xs text-muted-foreground">
                    {relativeTime(conversation.last_message_at)}
                  </span>
                </div>
                <div className="mt-0.5 truncate text-xs text-muted-foreground">
                  {participantLabel(conversation)}
                </div>
                {conversation.snippet && (
                  <div className="mt-0.5 truncate text-xs text-muted-foreground/70">
                    {conversation.snippet}
                  </div>
                )}
              </Link>
            </li>
          ))}
        </ul>
      )}
    </>
  );
}

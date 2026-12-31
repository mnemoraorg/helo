"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";

import { authClient, signOut } from "@/lib/auth-client";
import { fetchConversations, type ConversationSummary } from "@/lib/api";
import { relativeTime } from "@/lib/time";

type ListState =
  | { status: "loading" }
  | { status: "error"; message: string }
  | { status: "ok"; conversations: ConversationSummary[] };

function participantLabel(conversation: ConversationSummary): string {
  const names = conversation.participants.map(
    (participant) => participant.name ?? participant.address,
  );
  return names.join(", ");
}

export default function Home() {
  const router = useRouter();
  const { data: session, isPending } = authClient.useSession();
  const [list, setList] = useState<ListState>({ status: "loading" });

  useEffect(() => {
    if (!isPending && !session) {
      router.replace("/sign-in");
    }
  }, [isPending, session, router]);

  useEffect(() => {
    if (!session) return;
    let cancelled = false;
    fetchConversations()
      .then((body) => {
        if (!cancelled) setList({ status: "ok", conversations: body.conversations });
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
  }, [session]);

  if (isPending || !session) {
    return (
      <main className="flex min-h-svh items-center justify-center">
        <p className="text-sm text-neutral-500">Loading…</p>
      </main>
    );
  }

  return (
    <main className="mx-auto max-w-3xl p-8">
      <div className="flex items-center justify-between">
        <h1 className="text-xl font-semibold">Inbox</h1>
        <button
          type="button"
          onClick={() => void signOut().then(() => router.replace("/sign-in"))}
          className="text-sm text-neutral-500 underline"
        >
          Sign out
        </button>
      </div>

      {list.status === "loading" && (
        <p className="mt-8 text-sm text-neutral-500">Loading conversations…</p>
      )}

      {list.status === "error" && (
        <p className="mt-8 text-sm text-red-600">
          Could not load conversations: {list.message}
        </p>
      )}

      {list.status === "ok" && list.conversations.length === 0 && (
        <p className="mt-8 text-sm text-neutral-500">
          No conversations yet. Once mail syncs in, it will appear here.
        </p>
      )}

      {list.status === "ok" && list.conversations.length > 0 && (
        <ul className="mt-6 divide-y divide-neutral-200 rounded-lg border border-neutral-200 bg-white">
          {list.conversations.map((conversation) => (
            <li key={conversation.id}>
              <Link
                href={`/conversations/${conversation.id}`}
                className="block px-4 py-3 hover:bg-neutral-50"
              >
                <div className="flex items-baseline justify-between gap-4">
                  <span className="truncate text-sm font-medium">
                    {conversation.subject ?? "(no subject)"}
                  </span>
                  <span className="shrink-0 text-xs text-neutral-400">
                    {relativeTime(conversation.last_message_at)}
                  </span>
                </div>
                <div className="mt-0.5 truncate text-xs text-neutral-500">
                  {participantLabel(conversation)}
                </div>
                {conversation.snippet && (
                  <div className="mt-0.5 truncate text-xs text-neutral-400">
                    {conversation.snippet}
                  </div>
                )}
              </Link>
            </li>
          ))}
        </ul>
      )}
    </main>
  );
}

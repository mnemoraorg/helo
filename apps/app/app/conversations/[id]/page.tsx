"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import { useParams, useRouter } from "next/navigation";

import { authClient } from "@/lib/auth-client";
import { fetchConversation, type ConversationDetail } from "@/lib/api";
import { fullTime } from "@/lib/time";

type DetailState =
  | { status: "loading" }
  | { status: "error"; message: string }
  | { status: "ok"; conversation: ConversationDetail };

function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export default function ConversationPage() {
  const router = useRouter();
  const params = useParams<{ id: string }>();
  const { data: session, isPending } = authClient.useSession();
  const [detail, setDetail] = useState<DetailState>({ status: "loading" });

  useEffect(() => {
    if (!isPending && !session) {
      router.replace("/sign-in");
    }
  }, [isPending, session, router]);

  useEffect(() => {
    if (!session) return;
    let cancelled = false;
    fetchConversation(params.id)
      .then((conversation) => {
        if (!cancelled) setDetail({ status: "ok", conversation });
      })
      .catch((error: unknown) => {
        if (!cancelled) {
          setDetail({
            status: "error",
            message: error instanceof Error ? error.message : "Failed to load",
          });
        }
      });
    return () => {
      cancelled = true;
    };
  }, [session, params.id]);

  if (isPending || !session) {
    return (
      <main className="flex min-h-svh items-center justify-center">
        <p className="text-sm text-neutral-500">Loading…</p>
      </main>
    );
  }

  return (
    <main className="mx-auto max-w-3xl p-8">
      <Link href="/" className="text-sm text-neutral-500 underline">
        ← Back to inbox
      </Link>

      {detail.status === "loading" && (
        <p className="mt-8 text-sm text-neutral-500">Loading conversation…</p>
      )}

      {detail.status === "error" && (
        <p className="mt-8 text-sm text-red-600">
          Could not load conversation: {detail.message}
        </p>
      )}

      {detail.status === "ok" && (
        <>
          <h1 className="mt-4 text-xl font-semibold">
            {detail.conversation.subject ?? "(no subject)"}
          </h1>
          <ul className="mt-6 space-y-4">
            {detail.conversation.messages.map((message) => (
              <li
                key={message.id}
                className="rounded-lg border border-neutral-200 bg-white p-4"
              >
                <div className="flex items-baseline justify-between gap-4">
                  <span className="text-sm font-medium">
                    {message.from_name ?? message.from_address}
                    {message.from_name && (
                      <span className="ml-2 text-xs font-normal text-neutral-400">
                        {message.from_address}
                      </span>
                    )}
                  </span>
                  <span className="shrink-0 text-xs text-neutral-400">
                    {fullTime(message.sent_at)}
                  </span>
                </div>
                <p className="mt-3 whitespace-pre-wrap text-sm text-neutral-800">
                  {message.body_text ?? "(no plain-text body)"}
                </p>
                {message.attachments.length > 0 && (
                  <ul className="mt-3 flex flex-wrap gap-2">
                    {message.attachments.map((attachment) => (
                      <li
                        key={`${message.id}-${attachment.filename}`}
                        className="rounded border border-neutral-200 bg-neutral-50 px-2 py-1 text-xs text-neutral-600"
                      >
                        {attachment.filename} · {formatSize(attachment.size_bytes)}
                      </li>
                    ))}
                  </ul>
                )}
              </li>
            ))}
          </ul>
        </>
      )}
    </main>
  );
}

"use client";

import type * as React from "react";
import { useEffect, useState } from "react";
import Link from "next/link";
import { useParams } from "next/navigation";

import {
  fetchConversation,
  type ConversationDetail as ConversationDetailData,
} from "@/lib/api";
import { fullTime } from "@/lib/time";

type DetailState =
  | { status: "loading" }
  | { status: "error"; message: string }
  | { status: "ok"; conversation: ConversationDetailData };

function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export function ConversationDetail(): React.ReactElement {
  const params = useParams<{ id: string }>();
  const [detail, setDetail] = useState<DetailState>({ status: "loading" });

  useEffect(() => {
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
  }, [params.id]);

  return (
    <>
      <Link
        href="/"
        className="text-sm text-muted-foreground underline underline-offset-4"
      >
        ← Back to inbox
      </Link>

      {detail.status === "loading" && (
        <p className="mt-8 text-sm text-muted-foreground">Loading conversation…</p>
      )}

      {detail.status === "error" && (
        <p className="mt-8 text-sm text-destructive">
          Could not load conversation: {detail.message}
        </p>
      )}

      {detail.status === "ok" && (
        <>
          <h1 className="mt-4 text-xl font-medium tracking-tight">
            {detail.conversation.subject ?? "(no subject)"}
          </h1>
          <ul className="mt-6 space-y-4">
            {detail.conversation.messages.map((message) => (
              <li
                key={message.id}
                className="rounded-lg border border-border bg-card p-4"
              >
                <div className="flex items-baseline justify-between gap-4">
                  <span className="text-sm font-medium">
                    {message.from_name ?? message.from_address}
                    {message.from_name && (
                      <span className="ml-2 text-xs font-normal text-muted-foreground">
                        {message.from_address}
                      </span>
                    )}
                  </span>
                  <span className="shrink-0 text-xs text-muted-foreground">
                    {fullTime(message.sent_at)}
                  </span>
                </div>
                <p className="mt-3 whitespace-pre-wrap text-sm">
                  {message.body_text ?? "(no plain-text body)"}
                </p>
                {message.attachments.length > 0 && (
                  <ul className="mt-3 flex flex-wrap gap-2">
                    {message.attachments.map((attachment) => (
                      <li
                        key={`${message.id}-${attachment.filename}`}
                        className="rounded border border-border bg-muted px-2 py-1 text-xs text-muted-foreground"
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
    </>
  );
}

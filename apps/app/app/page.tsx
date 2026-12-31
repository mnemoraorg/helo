"use client";

import { useEffect, useState } from "react";
import { useRouter } from "next/navigation";

import { authClient, signOut } from "@/lib/auth-client";
import { env } from "@/lib/env";

type MeState =
  | { status: "loading" }
  | { status: "error"; message: string }
  | { status: "ok"; body: unknown };

export default function Home() {
  const router = useRouter();
  const { data: session, isPending } = authClient.useSession();
  const [me, setMe] = useState<MeState>({ status: "loading" });

  useEffect(() => {
    if (!isPending && !session) {
      router.replace("/sign-in");
    }
  }, [isPending, session, router]);

  useEffect(() => {
    if (!session) return;
    let cancelled = false;
    void (async () => {
      try {
        const response = await fetch(`${env.apiUrl}/api/v1/me`, {
          credentials: "include",
        });
        if (!cancelled) {
          if (response.ok) {
            setMe({ status: "ok", body: await response.json() });
          } else {
            setMe({ status: "error", message: `API returned ${response.status}` });
          }
        }
      } catch {
        if (!cancelled) setMe({ status: "error", message: "API unreachable" });
      }
    })();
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
        <h1 className="text-xl font-semibold">Helo inbox</h1>
        <button
          type="button"
          onClick={() => void signOut().then(() => router.replace("/sign-in"))}
          className="text-sm text-neutral-500 underline"
        >
          Sign out
        </button>
      </div>
      <p className="mt-2 text-sm text-neutral-500">
        Signed in as {session.user.email}
      </p>
      <div className="mt-6 rounded-md border border-neutral-200 bg-white p-4">
        <h2 className="text-sm font-medium">Auth chain proof — /api/v1/me</h2>
        {me.status === "loading" && (
          <p className="mt-2 text-sm text-neutral-500">Checking API session…</p>
        )}
        {me.status === "error" && (
          <p className="mt-2 text-sm text-red-600">{me.message}</p>
        )}
        {me.status === "ok" && (
          <pre className="mt-2 overflow-x-auto text-xs text-neutral-700">
            {JSON.stringify(me.body, null, 2)}
          </pre>
        )}
      </div>
    </main>
  );
}

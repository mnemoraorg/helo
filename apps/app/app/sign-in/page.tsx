"use client";

import { useEffect } from "react";
import { useRouter } from "next/navigation";

import { authClient, signInWithGoogle } from "@/lib/auth-client";

export default function SignInPage() {
  const router = useRouter();
  const { data: session, isPending } = authClient.useSession();

  useEffect(() => {
    if (!isPending && session) {
      router.replace("/");
    }
  }, [isPending, session, router]);

  return (
    <main className="flex min-h-svh items-center justify-center">
      <div className="w-full max-w-sm rounded-lg border border-neutral-200 bg-white p-8 shadow-sm">
        <h1 className="text-lg font-semibold">Sign in to Helo</h1>
        <p className="mt-1 text-sm text-neutral-500">
          Use the Google account connected to your support inbox.
        </p>
        <button
          type="button"
          onClick={() => void signInWithGoogle()}
          className="mt-6 w-full rounded-md bg-neutral-900 px-4 py-2 text-sm font-medium text-white hover:bg-neutral-700"
        >
          Continue with Google
        </button>
      </div>
    </main>
  );
}

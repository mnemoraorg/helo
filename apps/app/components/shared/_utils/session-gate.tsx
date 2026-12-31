"use client";

import type { ReactNode } from "react";
import { useEffect } from "react";
import { useRouter } from "next/navigation";

import { authClient } from "@/api/auth/client";

import { Spinner } from "@repo/ui-w/shared/spinner/spinner";

export function SessionGate({
  children,
}: Readonly<{ children: ReactNode }>): ReactNode {
  const router = useRouter();
  const { data: session, isPending } = authClient.useSession();

  useEffect(() => {
    if (!isPending && !session) {
      router.replace("/login");
    }
  }, [isPending, session, router]);

  if (isPending || !session) {
    return (
      <div className="flex min-h-svh items-center justify-center">
        <Spinner aria-label="Loading" />
      </div>
    );
  }

  return children;
}

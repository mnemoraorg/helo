"use client";

import type * as React from "react";
import { useState } from "react";

import { signInWithGoogle } from "@/api/auth/client";

import { Button } from "@repo/ui-w/shared/button/button";

export function GoogleSignInButton(): React.ReactElement {
  const [isPending, setIsPending] = useState<boolean>(false);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);

  async function handleClick(): Promise<void> {
    setErrorMessage(null);
    setIsPending(true);

    try {
      await signInWithGoogle();
    } catch {
      setIsPending(false);
      setErrorMessage("We couldn't start Google sign-in. Please try again.");
    }
  }

  return (
    <div className="flex w-full flex-col items-center gap-3">
      {errorMessage && (
        <p className="text-sm text-destructive" role="alert">
          {errorMessage}
        </p>
      )}
      {isPending && (
        <span className="sr-only" role="status">
          Redirecting to Google
        </span>
      )}
      <Button
        aria-busy={isPending}
        className="w-full"
        loading={isPending}
        onClick={handleClick}
        size="lg"
        type="button"
      >
        Continue with Google
      </Button>
    </div>
  );
}

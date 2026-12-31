"use client"

import type * as React from "react"
import { useState } from "react"

import { Google, Microsoft, Slack } from "@thesvg/react"

import { signInWithGoogle } from "@/api/auth/google/sign-in-with-google"

import { Button } from "@repo/ui-w/shared/button/button"

export function SignInButtons(): React.ReactElement {
  const [isPending, setIsPending] = useState<boolean>(false)
  const [errorMessage, setErrorMessage] = useState<string | null>(null)

  async function handleGoogleClick(): Promise<void> {
    setErrorMessage(null)
    setIsPending(true)

    try {
      await signInWithGoogle()
    } catch {
      setIsPending(false)
      setErrorMessage("We couldn't start Google sign-in. Please try again.")
    }
  }

  return (
    <div className="flex w-full flex-col gap-3">
      {errorMessage && (
        <p className="text-destructive text-center text-sm" role="alert">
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
        onClick={handleGoogleClick}
        size="lg"
        type="button"
        variant="outline"
      >
        <Google />
        Continue with Google
      </Button>
      <Button className="w-full" disabled size="lg" type="button" variant="outline">
        <Microsoft />
        Continue with Microsoft
      </Button>
      <Button className="w-full" disabled size="lg" type="button" variant="outline">
        <Slack />
        Continue with Slack
      </Button>
    </div>
  )
}

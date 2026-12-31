import type { Metadata } from "next"
import type { JSX } from "react"

import { NoiseField } from "@repo/ui-w/shared/background/background-noise-field"

import { SignInButtons } from "@/components/pages/login/_button/sign-in-buttons"

export const metadata: Metadata = {
  title: "Sign in",
}

export default function LoginPage(): JSX.Element {
  return (
    <div className="relative isolate flex min-h-svh flex-col items-center justify-center px-6 py-16">
      <NoiseField className="absolute inset-0 -z-10 opacity-10" />
      <div className="flex w-full max-w-xs flex-col items-center gap-2">
        <h1 className="font-serif text-4xl tracking-tight">Say helo.</h1>
        <p className="text-muted-foreground mb-6 text-center text-sm text-balance">
          All your customer conversations, in one calm place.
        </p>
        <div className="w-full">
          <SignInButtons />
        </div>
      </div>
    </div>
  )
}

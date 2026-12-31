import type { Metadata } from "next"
import type { JSX } from "react"

import { SignInButtons } from "@/components/pages/login/_button/sign-in-buttons"

export const metadata: Metadata = {
  title: "Sign in",
}

export default function LoginPage(): JSX.Element {
  return (
    <div className="flex min-h-svh flex-col items-center justify-center px-6 py-16">
      <div className="flex w-full max-w-xs flex-col items-center gap-2">
        <h1 className="text-3xl font-semibold tracking-tight">Helo</h1>
        <p className="text-muted-foreground mb-6 text-center text-sm text-balance">
          Self-hostable AI-native helpdesk for solo founders.
        </p>
        <div className="w-full">
          <SignInButtons />
        </div>
      </div>
    </div>
  )
}

import type { Metadata } from "next";
import type { JSX } from "react";

import { GoogleSignInButton } from "@/components/pages/login/_button/google-sign-in-button";

export const metadata: Metadata = {
  title: "Sign in",
};

export default function LoginPage(): JSX.Element {
  return (
    <div className="flex min-h-svh flex-col items-center justify-center px-6 py-16">
      <div className="flex w-full max-w-xs flex-col items-center">
        <h1 className="text-2xl font-medium tracking-tight">Helo</h1>
        <p className="mt-2 text-center text-sm text-balance text-muted-foreground">
          Self-hostable AI-native helpdesk for solo founders.
        </p>
        <div className="mt-8 w-full">
          <GoogleSignInButton />
        </div>
      </div>
    </div>
  );
}

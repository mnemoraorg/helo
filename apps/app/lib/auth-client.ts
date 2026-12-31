import { createAuthClient } from "better-auth/react";

import { env } from "@/lib/env";

export const authClient = createAuthClient({
  baseURL: env.authUrl,
  basePath: "/api/v1/auth",
  fetchOptions: { credentials: "include" },
});

export async function signInWithGoogle(): Promise<void> {
  await authClient.signIn.social({
    provider: "google",
    callbackURL: `${window.location.origin}/`,
  });
}

export async function signOut(): Promise<void> {
  await authClient.signOut();
}

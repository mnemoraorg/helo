import { authClient } from "@/api/auth/client"

export async function signInWithGoogle(): Promise<void> {
  await authClient.signIn.social({
    provider: "google",
    callbackURL: `${window.location.origin}/`,
  })
}

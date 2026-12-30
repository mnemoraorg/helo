import type { GoogleAccountStore } from "@/tokens/google-account-store";
import type { GoogleRefresher } from "@/tokens/google-refresher";

export type GoogleAccountRow = {
  id: string;
  access_token: string | null;
  access_token_expires_at: Date | null;
  refresh_token: string | null;
};

export type GoogleTokenResult =
  | { ok: true; accessToken: string; expiresAt: Date | null }
  | {
      ok: false;
      reason: "account_not_found" | "no_refresh_token" | "refresh_failed";
    };

export type GoogleTokenService = {
  getFreshAccessToken(authUserId: string): Promise<GoogleTokenResult>;
};

const EXPIRY_BUFFER_MS = 60_000;

type GoogleTokenServiceDependencies = {
  accountStore: GoogleAccountStore;
  refresher: GoogleRefresher;
  now?: () => number;
};

export function createGoogleTokenService({
  accountStore,
  refresher,
  now = () => Date.now(),
}: GoogleTokenServiceDependencies): GoogleTokenService {
  return {
    async getFreshAccessToken(authUserId: string): Promise<GoogleTokenResult> {
      const account = await accountStore.findAccount(authUserId);
      if (!account) {
        return { ok: false, reason: "account_not_found" };
      }

      const expiresAtMs = account.access_token_expires_at
        ? new Date(account.access_token_expires_at).getTime()
        : 0;
      const isFresh =
        account.access_token !== null && expiresAtMs - now() > EXPIRY_BUFFER_MS;

      if (isFresh) {
        return {
          ok: true,
          accessToken: account.access_token as string,
          expiresAt: account.access_token_expires_at,
        };
      }

      if (!account.refresh_token) {
        return { ok: false, reason: "no_refresh_token" };
      }

      const refreshed = await refresher(account.refresh_token);
      if (!refreshed.ok) {
        return { ok: false, reason: "refresh_failed" };
      }

      const expiresAt = new Date(now() + refreshed.expiresInSeconds * 1000);
      await accountStore.updateTokens({
        accountId: account.id,
        accessToken: refreshed.accessToken,
        accessTokenExpiresAt: expiresAt,
        refreshToken: refreshed.refreshToken ?? account.refresh_token,
        updatedAt: new Date(now()),
      });

      return { ok: true, accessToken: refreshed.accessToken, expiresAt };
    },
  };
}

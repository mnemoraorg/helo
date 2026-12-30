export const GOOGLE_TOKEN_ENDPOINT = "https://oauth2.googleapis.com/token";

export type GoogleRefreshOutcome =
  | {
      ok: true;
      accessToken: string;
      expiresInSeconds: number;
      refreshToken: string | null;
    }
  | { ok: false };

export type GoogleRefresher = (
  refreshToken: string,
) => Promise<GoogleRefreshOutcome>;

type GoogleRefreshResponse = {
  access_token?: string;
  expires_in?: number;
  refresh_token?: string;
};

export function createGoogleRefresher(
  google: { clientId: string; clientSecret: string },
  tokenEndpoint: string = GOOGLE_TOKEN_ENDPOINT,
): GoogleRefresher {
  return async (refreshToken) => {
    const body = new URLSearchParams({
      client_id: google.clientId,
      client_secret: google.clientSecret,
      refresh_token: refreshToken,
      grant_type: "refresh_token",
    });

    let response: Response;
    try {
      response = await fetch(tokenEndpoint, {
        method: "POST",
        headers: { "Content-Type": "application/x-www-form-urlencoded" },
        body,
      });
    } catch {
      return { ok: false };
    }

    if (!response.ok) {
      return { ok: false };
    }

    let tokens: GoogleRefreshResponse;
    try {
      tokens = (await response.json()) as GoogleRefreshResponse;
    } catch {
      return { ok: false };
    }

    if (!tokens.access_token || !tokens.expires_in) {
      return { ok: false };
    }

    return {
      ok: true,
      accessToken: tokens.access_token,
      expiresInSeconds: tokens.expires_in,
      refreshToken: tokens.refresh_token ?? null,
    };
  };
}

import { describe, expect, it, mock } from "bun:test";

import { createApp } from "@/app";
import { createGoogleTokenService } from "@/modules/google/tokens/service";
import type { GoogleTokenResult } from "@/modules/google/tokens/service";

const cors = {
  allowedHeaders: ["Content-Type", "Authorization"],
  allowedMethods: ["GET", "POST", "OPTIONS"],
  allowedOrigins: ["http://localhost:50000"],
  allowCredentials: true,
  exposedHeaders: [],
};

const SECRET = "test-internal-secret";

function appWithResult(result: GoogleTokenResult, calls?: string[]) {
  return createApp({
    cors,
    authHandler: () => new Response("unused"),
    internal: {
      serviceSecret: SECRET,
      googleTokens: {
        getFreshAccessToken: mock(
          (authUserId: string): Promise<GoogleTokenResult> => {
            calls?.push(authUserId);
            return Promise.resolve(result);
          },
        ),
      },
    },
  });
}

function request(secret?: string, body?: unknown) {
  const headers: Record<string, string> = {
    "Content-Type": "application/json",
  };
  if (secret) headers["authorization"] = `Bearer ${secret}`;
  return {
    method: "POST",
    headers,
    body: JSON.stringify(body ?? { authUserId: "user_1" }),
  };
}

describe("internal google token door", () => {
  it("returns a fresh access token for an authorized caller", async () => {
    const calls: string[] = [];
    const app = appWithResult(
      {
        ok: true,
        accessToken: "ya29.fresh",
        expiresAt: new Date("2027-01-01T00:00:00Z"),
      },
      calls,
    );

    const response = await app.request(
      "/api/v1/internal/tokens/google",
      request(SECRET),
    );

    expect(response.status).toBe(200);
    const json = await response.json();
    expect(json.accessToken).toBe("ya29.fresh");
    expect(json.expiresAt).toBe("2027-01-01T00:00:00.000Z");
    expect(calls).toEqual(["user_1"]);
  });

  it("rejects callers without a bearer token", async () => {
    const app = appWithResult({ ok: false, reason: "account_not_found" });

    const response = await app.request(
      "/api/v1/internal/tokens/google",
      request(),
    );

    expect(response.status).toBe(401);
    const json = await response.json();
    expect(json.error.code).toBe("unauthorized");
  });

  it("rejects callers with a wrong secret", async () => {
    const app = appWithResult({ ok: false, reason: "account_not_found" });

    const response = await app.request(
      "/api/v1/internal/tokens/google",
      request("wrong-secret"),
    );

    expect(response.status).toBe(401);
  });

  it("rejects secrets differing only in trailing characters", async () => {
    const app = appWithResult({ ok: false, reason: "account_not_found" });

    const response = await app.request(
      "/api/v1/internal/tokens/google",
      request(SECRET + "x"),
    );

    expect(response.status).toBe(401);
  });

  it("fails closed when the service secret is not configured", async () => {
    const app = createApp({
      cors,
      authHandler: () => new Response("unused"),
      internal: {
        serviceSecret: undefined,
        googleTokens: {
          getFreshAccessToken: mock((): Promise<GoogleTokenResult> =>
            Promise.resolve({ ok: false, reason: "account_not_found" }),
          ),
        },
      },
    });

    const response = await app.request(
      "/api/v1/internal/tokens/google",
      request(SECRET),
    );

    expect(response.status).toBe(503);
  });

  it("rejects requests without an authUserId", async () => {
    const app = appWithResult({ ok: false, reason: "account_not_found" });

    const response = await app.request(
      "/api/v1/internal/tokens/google",
      request(SECRET, {}),
    );

    expect(response.status).toBe(400);
    const json = await response.json();
    expect(json.error.code).toBe("invalid_request");
  });

  it("maps a missing google account to 404", async () => {
    const app = appWithResult({ ok: false, reason: "account_not_found" });

    const response = await app.request(
      "/api/v1/internal/tokens/google",
      request(SECRET),
    );

    expect(response.status).toBe(404);
    const json = await response.json();
    expect(json.error.code).toBe("account_not_found");
  });

  it("maps missing offline access to 409", async () => {
    const app = appWithResult({ ok: false, reason: "no_refresh_token" });

    const response = await app.request(
      "/api/v1/internal/tokens/google",
      request(SECRET),
    );

    expect(response.status).toBe(409);
    const json = await response.json();
    expect(json.error.code).toBe("no_refresh_token");
  });

  it("maps a failed google refresh to 502", async () => {
    const app = appWithResult({ ok: false, reason: "refresh_failed" });

    const response = await app.request(
      "/api/v1/internal/tokens/google",
      request(SECRET),
    );

    expect(response.status).toBe(502);
    const json = await response.json();
    expect(json.error.code).toBe("google_refresh_failed");
  });

  it("is not registered when internal dependencies are absent", async () => {
    const app = createApp({
      cors,
      authHandler: () => new Response("unused"),
    });

    const response = await app.request(
      "/api/v1/internal/tokens/google",
      request(SECRET),
    );

    expect(response.status).toBe(404);
  });
});

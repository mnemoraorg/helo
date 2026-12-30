import { describe, expect, it } from "bun:test";

import { createApp } from "@/app";

const cors = {
  allowedHeaders: ["Content-Type"],
  allowedMethods: ["GET", "POST", "OPTIONS"],
  allowedOrigins: ["http://localhost:50000"],
  allowCredentials: true,
  exposedHeaders: [],
};

describe("BetterAuth route forwarding", () => {
  it("forwards the versioned auth base path to the auth handler", async () => {
    const seen: string[] = [];
    const app = createApp({
      cors,
      authHandler: (request) => {
        seen.push(new URL(request.url).pathname);
        return new Response("auth-ok", { status: 202 });
      },
    });

    const response = await app.request("/api/v1/auth/get-session");

    expect(response.status).toBe(202);
    expect(await response.text()).toBe("auth-ok");
    expect(seen).toEqual(["/api/v1/auth/get-session"]);
  });

  it("forwards the Google callback path to the auth handler", async () => {
    const seen: string[] = [];
    const app = createApp({
      cors,
      authHandler: (request) => {
        seen.push(new URL(request.url).pathname);
        return new Response("google-callback", { status: 200 });
      },
    });

    const response = await app.request(
      "/api/v1/auth/callback/google?code=test&state=test",
    );

    expect(response.status).toBe(200);
    expect(await response.text()).toBe("google-callback");
    expect(seen).toEqual(["/api/v1/auth/callback/google"]);
  });

  it("carries the request ID onto forwarded auth responses", async () => {
    const app = createApp({
      cors,
      authHandler: () => new Response("auth-ok", { status: 202 }),
    });

    const response = await app.request("/api/v1/auth/get-session", {
      headers: { "x-request-id": "forwarded-request-id" },
    });
    expect(response.headers.get("x-request-id")).toBe("forwarded-request-id");
  });

  it("returns the helo error shape for unknown paths", async () => {
    const app = createApp({
      cors,
      authHandler: () => new Response("unused"),
    });

    const response = await app.request("/api/v1/not-found");
    expect(response.status).toBe(404);
    expect(await response.json()).toEqual({
      error: { code: "not_found", message: "Not found" },
    });
  });
});

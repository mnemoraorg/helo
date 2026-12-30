import { describe, expect, it } from "bun:test";

import { createApp } from "@/app";

const cors = {
  allowedHeaders: ["Content-Type"],
  allowedMethods: ["GET", "POST", "OPTIONS"],
  allowedOrigins: ["http://localhost:50000"],
  allowCredentials: true,
  exposedHeaders: [],
};

describe("GET /api/v1/health", () => {
  it("returns ok for helo-auth", async () => {
    const app = createApp({
      cors,
      authHandler: () => new Response("ok"),
    });

    const response = await app.request("/api/v1/health");
    expect(response.status).toBe(200);
    expect(await response.json()).toEqual({
      status: "ok",
      service: "helo-auth",
    });
  });

  it("generates a request ID response header", async () => {
    const app = createApp({
      cors,
      authHandler: () => new Response("ok"),
    });

    const response = await app.request("/api/v1/health");
    expect(response.headers.get("x-request-id")).toMatch(/^[a-f0-9]{32}$/);
  });

  it("preserves a valid incoming request ID", async () => {
    const app = createApp({
      cors,
      authHandler: () => new Response("ok"),
    });

    const response = await app.request("/api/v1/health", {
      headers: { "x-request-id": "test-request-id" },
    });
    expect(response.headers.get("x-request-id")).toBe("test-request-id");
  });

  it("ignores a malformed incoming request ID", async () => {
    const app = createApp({
      cors,
      authHandler: () => new Response("ok"),
    });

    const response = await app.request("/api/v1/health", {
      headers: { "x-request-id": "bad id with spaces" },
    });
    expect(response.headers.get("x-request-id")).not.toBe("bad id with spaces");
  });
});

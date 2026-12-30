import { describe, expect, it, spyOn } from "bun:test";

import { createApp } from "@/app";

const cors = {
  allowedHeaders: ["Content-Type"],
  allowedMethods: ["GET", "POST", "OPTIONS"],
  allowedOrigins: ["http://localhost:50000"],
  allowCredentials: true,
  exposedHeaders: [],
};

describe("access logging", () => {
  it("logs method, path, status, duration, and request ID without query strings", async () => {
    const logSpy = spyOn(console, "log").mockImplementation(() => {});
    try {
      const app = createApp({
        cors,
        authHandler: () => new Response("ok"),
      });

      const response = await app.request("/api/v1/health?token=secret-value", {
        headers: { "x-request-id": "log-test-request-id" },
      });
      expect(response.status).toBe(200);

      const entries = logSpy.mock.calls.map((call) => String(call[0]));
      const accessEntries = entries.filter((entry) =>
        entry.includes("helo.auth.access"),
      );
      expect(accessEntries).toHaveLength(1);

      const entry = accessEntries[0]!;
      expect(entry).toContain("request_id=log-test-request-id");
      expect(entry).toContain("method=GET");
      expect(entry).toContain("path=/api/v1/health");
      expect(entry).toContain("status=200");
      expect(entry).toContain("duration_ms=");
      expect(entry).not.toContain("token");
      expect(entry).not.toContain("secret-value");
    } finally {
      logSpy.mockRestore();
    }
  });
});

import type { Hono } from "hono";

export function registerHealthRoutes(app: Hono): void {
  app.get("/api/v1/health", (context) =>
    context.json({ status: "ok", service: "helo-auth" }),
  );
}

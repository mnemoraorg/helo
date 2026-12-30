import { Hono } from "hono";

import type { CorsConfig } from "@config/_types";
import { accessLog } from "@/http/middleware/access-log";
import { createCorsMiddleware } from "@/http/middleware/cors";
import { requestContext } from "@/http/middleware/request-context";
import { registerHealthRoutes } from "@/http/routes/health";
import {
  registerInternalRoutes,
  type InternalDependencies,
} from "@/http/routes/internal/tokens";
import { registerV1Routes, type AuthHandler } from "@/http/routes/v1/routes";

type AppDependencies = {
  cors: CorsConfig;
  authHandler: AuthHandler;
  internal?: InternalDependencies;
};

export function createApp({
  cors,
  authHandler,
  internal,
}: AppDependencies): Hono {
  const app = new Hono();

  app.use("*", accessLog);
  app.use("*", requestContext);
  app.use("*", createCorsMiddleware(cors));

  registerHealthRoutes(app);
  registerV1Routes(app, authHandler);
  if (internal) {
    registerInternalRoutes(app, internal);
  }

  app.notFound((context) =>
    context.json({ error: { code: "not_found", message: "Not found" } }, 404),
  );

  return app;
}

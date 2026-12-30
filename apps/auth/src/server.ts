import { buildConfig } from "@config/_index";
import { createApp } from "@/app";
import { createAuth } from "@/auth/better-auth";
import { createPostgresDatabase } from "@/db/postgres/client";
import { createGoogleAccountStore } from "@/modules/google/tokens/account-store";
import { createGoogleRefresher } from "@/modules/google/tokens/refresher";
import { createGoogleTokenService } from "@/modules/google/tokens/service";

export async function startServer() {
  const config = buildConfig();
  const { authDatabase, postgresPool } = createPostgresDatabase(
    config.database.url,
  );
  const auth = createAuth(authDatabase, config);

  try {
    await postgresPool.query("SELECT 1");
    const authContext = await auth.$context;
    await authContext.checkSchema?.();
  } catch {
    await postgresPool.end();
    throw new Error(
      "Auth database validation failed; verify PostgreSQL and run db:migrate.",
    );
  }

  const app = createApp({
    cors: config.cors,
    devTools: config.application.environment === "development",
    authHandler: (request) => auth.handler(request),
    internal: {
      serviceSecret: config.internal.serviceSecret,
      googleTokens: createGoogleTokenService({
        accountStore: createGoogleAccountStore(authDatabase),
        refresher: createGoogleRefresher(config.google),
      }),
    },
  });

  const server = Bun.serve({
    port: config.application.port,
    fetch: (request, server) =>
      app.fetch(request, { remoteAddress: server.requestIP(request)?.address }),
  });

  const shutdown = async () => {
    server.stop(true);
    await postgresPool.end();
  };
  process.once("SIGINT", () => void shutdown());
  process.once("SIGTERM", () => void shutdown());

  console.log(`[AUTH SERVER] PORT ${config.application.port}`);
  return server;
}

if (import.meta.main) {
  startServer().catch((error: unknown) => {
    console.error(
      error instanceof Error
        ? `[AUTH SERVER] ${error.message}`
        : "[AUTH SERVER] Startup failed.",
    );
    process.exitCode = 1;
  });
}

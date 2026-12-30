import { getMigrations } from "better-auth/db/migration";

import { buildConfig } from "@config/_index";
import { createAuth } from "@/auth/better-auth";
import { createPostgresDatabase } from "@/db/postgres/client";

async function migrate(): Promise<void> {
  const config = buildConfig();
  const { authDatabase, postgresPool } = createPostgresDatabase(
    config.database.url,
  );

  try {
    await postgresPool.query("create schema if not exists auth");
    const auth = createAuth(authDatabase, config);
    const migration = await getMigrations(auth.options, {
      throwOnUnsafe: true,
    });
    await migration.runMigrations();
  } finally {
    await postgresPool.end();
  }
}

if (import.meta.main) {
  migrate().catch((error: unknown) => {
    console.error(
      `BetterAuth migration failed (${error instanceof Error ? error.name : "unknown error"})`,
    );
    process.exitCode = 1;
  });
}

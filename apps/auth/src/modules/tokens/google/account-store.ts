import { sql } from "kysely";

import type { createPostgresDatabase } from "@/db/postgres/client";

type AuthDatabase = ReturnType<typeof createPostgresDatabase>["authDatabase"];

export type GoogleAccountRow = {
  id: string;
  access_token: string | null;
  access_token_expires_at: Date | null;
  refresh_token: string | null;
};

export type GoogleAccountStore = {
  findAccount(authUserId: string): Promise<GoogleAccountRow | null>;
  updateTokens(input: {
    accountId: string;
    accessToken: string;
    accessTokenExpiresAt: Date;
    refreshToken: string | null;
    updatedAt: Date;
  }): Promise<void>;
};

export function createGoogleAccountStore(
  database: AuthDatabase,
): GoogleAccountStore {
  return {
    async findAccount(authUserId) {
      const result = await sql<GoogleAccountRow>`
        select id, access_token, access_token_expires_at, refresh_token
        from auth.account
        where user_id = ${authUserId} and provider_id = 'google'
        limit 1
      `.execute(database);

      return result.rows[0] ?? null;
    },

    async updateTokens({
      accountId,
      accessToken,
      accessTokenExpiresAt,
      refreshToken,
      updatedAt,
    }) {
      await sql`
        update auth.account
        set access_token = ${accessToken},
            access_token_expires_at = ${accessTokenExpiresAt},
            refresh_token = ${refreshToken},
            updated_at = ${updatedAt}
        where id = ${accountId}
      `.execute(database);
    },
  };
}

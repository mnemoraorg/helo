import { betterAuth } from "better-auth";

import type { AuthAppConfig } from "@config/_index";
import type { createPostgresDatabase } from "@/db/postgres/client";
import { userModel } from "@/models/user";

type AuthDatabase = ReturnType<typeof createPostgresDatabase>["authDatabase"];

export function createAuth(authDatabase: AuthDatabase, config: AuthAppConfig) {
  return betterAuth({
    appName: "helo",
    baseURL: config.betterAuth.url,
    basePath: "/api/v1/auth",
    secret: config.betterAuth.secret,
    trustedOrigins: config.cors.allowedOrigins,
    advanced: {
      cookiePrefix: "helo",
      useSecureCookies: config.application.environment !== "development",
      ...(config.betterAuth.cookieDomain
        ? {
            crossSubDomainCookies: {
              enabled: true,
              domain: config.betterAuth.cookieDomain.replace(/^\./, ""),
            },
          }
        : {}),
    },
    database: {
      db: authDatabase,
      type: "postgres",
      schemaName: "auth",
    },
    user: userModel,
    session: {
      expiresIn: 60 * 60 * 24 * 7,
      updateAge: 60 * 60 * 24,
      fields: {
        createdAt: "created_at",
        expiresAt: "expires_at",
        ipAddress: "ip_address",
        updatedAt: "updated_at",
        userAgent: "user_agent",
        userId: "user_id",
      },
    },
    account: {
      fields: {
        accessToken: "access_token",
        accessTokenExpiresAt: "access_token_expires_at",
        accountId: "account_id",
        createdAt: "created_at",
        idToken: "id_token",
        providerId: "provider_id",
        refreshToken: "refresh_token",
        refreshTokenExpiresAt: "refresh_token_expires_at",
        updatedAt: "updated_at",
        userId: "user_id",
      },
    },
    verification: {
      fields: {
        createdAt: "created_at",
        expiresAt: "expires_at",
        updatedAt: "updated_at",
      },
    },
    socialProviders: {
      google: {
        clientId: config.google.clientId,
        clientSecret: config.google.clientSecret,
        accessType: "offline",
        prompt: "consent",
        scope: ["https://www.googleapis.com/auth/gmail.readonly"],
      },
    },
    emailAndPassword: {
      enabled: false,
    },
    rateLimit: {
      enabled: config.application.environment !== "development",
      storage: "database",
      modelName: "rate_limit",
      fields: {
        lastRequest: "last_request",
      },
    },
  });
}

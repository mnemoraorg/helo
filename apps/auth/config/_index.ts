import { loadApplicationConfig } from "@config/app";
import { loadBetterAuthConfig } from "@config/better-auth";
import { loadCorsConfig } from "@config/cors";
import { loadDatabaseConfig } from "@config/db";
import { loadGoogleConfig } from "@config/google";

export function buildConfig() {
  const application = loadApplicationConfig();
  const betterAuth = loadBetterAuthConfig();
  const cors = loadCorsConfig();
  const database = loadDatabaseConfig();
  const google = loadGoogleConfig();

  if (betterAuth.cookieDomain) {
    const cookieDomain = betterAuth.cookieDomain.replace(/^\./, "");
    const includesOriginOutsideCookieDomain = cors.allowedOrigins.some(
      (origin) => {
        const hostname = new URL(origin).hostname;
        return (
          hostname !== cookieDomain && !hostname.endsWith(`.${cookieDomain}`)
        );
      },
    );
    if (includesOriginOutsideCookieDomain) {
      throw new Error(
        "BETTER_AUTH_COOKIE_DOMAIN must cover every allowed browser origin",
      );
    }
  }

  return {
    application,
    betterAuth,
    cors,
    database,
    google,
  };
}

export type AuthAppConfig = ReturnType<typeof buildConfig>;

import { createHash, timingSafeEqual } from "node:crypto";

import type { Context, Hono } from "hono";
import type { ContentfulStatusCode } from "hono/utils/http-status";

import type { GoogleTokenService } from "@/modules/tokens/google/service";

export type InternalDependencies = {
  serviceSecret: string | undefined;
  googleTokens: GoogleTokenService;
};

function secretsEqual(provided: string, expected: string): boolean {
  const providedHash = createHash("sha256").update(provided).digest();
  const expectedHash = createHash("sha256").update(expected).digest();
  return timingSafeEqual(providedHash, expectedHash);
}

function bearerToken(header: string | undefined): string | null {
  if (!header?.startsWith("Bearer ")) {
    return null;
  }
  const token = header.slice("Bearer ".length).trim();
  return token.length > 0 ? token : null;
}

function errorResponse(
  context: Context,
  status: ContentfulStatusCode,
  code: string,
  message: string,
) {
  return context.json({ error: { code, message } }, status);
}

export function registerInternalRoutes(
  app: Hono,
  { serviceSecret, googleTokens }: InternalDependencies,
): void {
  app.post("/api/v1/internal/tokens/google", async (context) => {
    if (!serviceSecret) {
      return errorResponse(
        context,
        503,
        "service_unavailable",
        "internal token service is not configured",
      );
    }

    const token = bearerToken(context.req.header("authorization"));
    if (!token || !secretsEqual(token, serviceSecret)) {
      return errorResponse(context, 401, "unauthorized", "unauthorized");
    }

    const body = await context.req.json().catch(() => null);
    const authUserId =
      body && typeof body.authUserId === "string" ? body.authUserId.trim() : "";
    if (!authUserId) {
      return errorResponse(
        context,
        400,
        "invalid_request",
        "authUserId is required",
      );
    }

    const result = await googleTokens.getFreshAccessToken(authUserId);

    if (!result.ok) {
      if (result.reason === "account_not_found") {
        return errorResponse(
          context,
          404,
          "account_not_found",
          "no google account is linked for this user",
        );
      }
      if (result.reason === "no_refresh_token") {
        return errorResponse(
          context,
          409,
          "no_refresh_token",
          "the linked google account has no offline access; re-consent is required",
        );
      }
      return errorResponse(
        context,
        502,
        "google_refresh_failed",
        "google rejected the token refresh",
      );
    }

    return context.json({
      accessToken: result.accessToken,
      expiresAt: result.expiresAt?.toISOString() ?? null,
    });
  });
}

import { describe, expect, it } from "bun:test";

import { loadApplicationConfig } from "@config/app";
import { loadBetterAuthConfig } from "@config/better-auth";
import { loadCorsConfig } from "@config/cors";
import { loadGoogleConfig } from "@config/google";

describe("auth configuration", () => {
  it("defaults to the reserved local auth port", () => {
    expect(loadApplicationConfig({})).toEqual({
      environment: "development",
      port: 50081,
    });
  });

  it("parses credentialed CORS configuration", () => {
    const config = loadCorsConfig({
      CORS_ALLOWED_ORIGINS: "http://localhost:50000",
      CORS_ALLOWED_METHODS: "GET,POST,OPTIONS",
      CORS_ALLOWED_HEADERS: "Content-Type,Authorization",
      CORS_EXPOSE_HEADERS: "",
      CORS_ALLOW_CREDENTIALS: "true",
    });

    expect(config).toEqual({
      allowedHeaders: ["Content-Type", "Authorization"],
      allowedMethods: ["GET", "POST", "OPTIONS"],
      allowedOrigins: ["http://localhost:50000"],
      allowCredentials: true,
      exposedHeaders: [],
    });
  });

  it("rejects CORS origins with paths", () => {
    expect(() =>
      loadCorsConfig({
        CORS_ALLOWED_ORIGINS: "http://localhost:50000/path",
        CORS_ALLOWED_METHODS: "GET",
        CORS_ALLOWED_HEADERS: "Content-Type",
        CORS_EXPOSE_HEADERS: "",
        CORS_ALLOW_CREDENTIALS: "true",
      }),
    ).toThrow("Invalid auth configuration");
  });

  it("loads BetterAuth and Google configuration", () => {
    const secret = "0123456789abcdef0123456789abcdef";
    const betterAuth = loadBetterAuthConfig({
      ENVIRONMENT: "development",
      BETTER_AUTH_SECRET: secret,
      BETTER_AUTH_URL: "http://localhost:50081",
      BETTER_AUTH_COOKIE_DOMAIN: "",
    });
    const google = loadGoogleConfig({
      GOOGLE_CLIENT_ID: "google-client-id",
      GOOGLE_CLIENT_SECRET: "google-client-secret",
    });

    expect(betterAuth).toEqual({
      cookieDomain: undefined,
      secret,
      url: "http://localhost:50081",
    });
    expect(google).toEqual({
      clientId: "google-client-id",
      clientSecret: "google-client-secret",
    });
  });

  it("requires Google credentials to be present", () => {
    expect(() =>
      loadGoogleConfig({ GOOGLE_CLIENT_ID: "", GOOGLE_CLIENT_SECRET: "" }),
    ).toThrow("Invalid auth configuration");
  });

  it("rejects production auth URLs without HTTPS", () => {
    expect(() =>
      loadBetterAuthConfig({
        ENVIRONMENT: "production",
        BETTER_AUTH_SECRET: "0123456789abcdef0123456789abcdef",
        BETTER_AUTH_URL: "http://auth.example.com",
        BETTER_AUTH_COOKIE_DOMAIN: "example.com",
      }),
    ).toThrow("Invalid auth configuration");
  });

  it("rejects cookie domains outside the auth hostname hierarchy", () => {
    expect(() =>
      loadBetterAuthConfig({
        ENVIRONMENT: "development",
        BETTER_AUTH_SECRET: "0123456789abcdef0123456789abcdef",
        BETTER_AUTH_URL: "http://localhost:50081",
        BETTER_AUTH_COOKIE_DOMAIN: "example.com",
      }),
    ).toThrow("Invalid auth configuration");
  });
});

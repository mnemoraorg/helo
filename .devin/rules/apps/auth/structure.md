---
description: "Helo auth service structure, runtime, ownership, and safety rules"
trigger: glob
globs: "apps/auth/**"
---

# Auth service rules

`apps/auth/` is a standalone Bun/TypeScript service. Hono owns HTTP routing and CORS; BetterAuth owns Google sign-in identity linkage, browser sessions, verification records, and opaque auth user IDs.

## Ownership boundaries

- BetterAuth owns identity credentials, Google account linkage, browser sessions, verification records, OAuth tokens, and opaque auth user IDs.
- Helo domain services must not store credential hashes, Google OAuth tokens, or BetterAuth session records; they validate sessions through this service and link domain records only through opaque `auth_user_id` values.
- Agent/staff permissions are workspace-scoped business data owned by the future domain API, not global BetterAuth roles.
- Authentication (who the user is) lives here; authorization (what they may do) stays close to the owning business logic.

## Credential policy

- Google sign-in is the only implemented credential method for the first auth slice. Email/password authentication is undecided and must not be enabled unless the product decision changes.
- Google OAuth client ID and secret come from environment configuration; never commit real credentials.
- Configure the BetterAuth `baseURL` explicitly so Google callback URLs are stable.
- Use `/api/v1/auth` as the BetterAuth base path.
- The local Google redirect URI is `http://localhost:50081/api/v1/auth/callback/google`; update it if the approved base path or local auth URL changes.

## Gmail and offline access

- The Google provider requests `accessType: "offline"`, `prompt: "consent"`, and the `gmail.readonly` scope so support-mailbox refresh tokens are issued for future inbox ingestion.
- `gmail.readonly` is a restricted Google scope. In Testing mode, accounts that must consent to it must be registered as test users in the consent screen; non-sensitive sign-in scopes do not hit that gate.
- The `auth.account` scope column can lag behind the real granted scopes; treat actual token capability as truth and verify with Google's tokeninfo endpoint when debugging.

## Internal token door

- `POST /api/v1/internal/tokens/google` is the service-to-service path for other helo backends to obtain a fresh Google access token for a linked account. It is not a browser endpoint and stays out of the public Postman contract.
- Callers authenticate with `Authorization: Bearer` matching `INTERNAL_SERVICE_SECRET`; compare secrets in constant time. When the secret is not configured the route fails closed with `503`. Never log or commit the secret.
- The service refreshes against Google only when the stored access token expires within a 60-second buffer, persists rotated refresh tokens when Google returns them, and never returns refresh tokens to callers — access tokens only.
- Error semantics use the helo envelope: wrong or missing bearer is `401`, missing `authUserId` is `400`, no linked Google account is `404`, no offline access (no refresh token) is `409`, and a rejected Google refresh is `502` — a rejected refresh usually means the user revoked access and must re-consent.
- Token ownership stays in this service: domain services must not read `auth.account` directly, copy OAuth client credentials, or implement their own refresh logic.

## Module layout

- `src/modules/` owns feature modules organized provider-first. `src/modules/google/` owns the Google integration; its token logic lives in `tokens/` with `service.ts` (freshness decisions), `account-store.ts` (persistence adapter), and `refresher.ts` (provider HTTP adapter). Add further capabilities under the owning provider directory (`google/<capability>/`) and parallel providers as sibling directories (`microsoft/tokens/`); do not branch provider logic with conditionals inside another provider's files.
- `src/models/` owns table and schema mapping definitions such as the BetterAuth user model.
- `src/http/routes/` owns thin transport handlers; keep token-refresh decisions and provider HTTP details inside the owning module.
- Row-shaped types belong to their persistence adapter, not the service logic that consumes them.

## Runtime and persistence

- Use Bun for scripts and TypeScript execution.
- Use Hono for HTTP routing and credentialed CORS.
- Use Kysely + `pg` to connect BetterAuth to PostgreSQL.
- BetterAuth tables live in the PostgreSQL `auth` schema of the hosted database shared with other helo services; never let domain tables migrate into the `auth` schema.
- Configure BetterAuth field mappings so physical columns remain snake_case, including rate-limit fields.
- Run BetterAuth migrations explicitly with `bun run db:migrate`; never run them automatically at service startup.
- Validate configuration at startup and fail closed when required auth secrets or database configuration are missing.
- Keep trusted browser origins explicit; credentialed CORS must never use a wildcard origin.

## Logging and security

- The access log may log request IDs, methods, paths without query strings, statuses, and durations — one line per request.
- Never log request bodies, cookies, authorization headers, OAuth tokens, credentials, session tokens, database URLs, or secrets.
- Use secure cookies outside development.
- Production cookie-domain and trusted-origin behavior is part of the deployment contract; do not invent production values locally.
- Keep `.env.example` safe and never commit `.env` files or credentials.

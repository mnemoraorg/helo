---
description: "Helo Rust API authentication-integration rules. Apply when changing session validation, auth-service clients, current-user behavior, or identity ownership in the Rust API."
trigger: model_decision
---

# API authentication integration rules

Authentication is provided by the standalone `apps/auth` BetterAuth service. The Rust API must not embed BetterAuth, store credential hashes, store OAuth provider tokens, or own browser-session persistence.

## Integration boundary

- Browser clients authenticate with `apps/auth` directly for Google sign-in and session behavior.
- Browser clients send credentialed requests to the Rust API for product/domain operations.
- The Rust API validates browser sessions through `apps/auth` before accessing protected domain behavior.
- After validation, the Rust API uses the opaque BetterAuth user ID as `auth_user_id`.
- Helo domain users are find-or-create records owned by the Rust API and linked by unique `auth_user_id`.

## Implemented session-validation contract

- `AUTH_SERVICE_URL` points the API at the auth service (for example `http://localhost:50081`). It is optional at boot, but protected routes fail closed with `503` when it is absent.
- Protected routes use the `AuthUser` extractor, which forwards the incoming `Cookie` header verbatim to `GET {AUTH_SERVICE_URL}/api/v1/auth/get-session` with a 3-second timeout. The API never parses, stores, or logs session tokens.
- The extractor also forwards the incoming `x-request-id` header so the auth service access log correlates with the API request.
- Error semantics: missing cookie or a null/expired session is `401`; an unreachable, misconfigured, timing-out, or 5xx auth service is a controlled `503` — never silently treated as an anonymous user and never allowed through.
- `GET /api/v1/me` is the minimal proof route and returns the domain user linked by opaque `auth_user_id`. Email, name, and other profile data remain owned by the auth service and must not be exposed by the API.
- Cookies are host-scoped, not port-scoped, so locally the browser sends the `helo.session_token` cookie to every `localhost` port; in production, shared-domain cookie configuration is a deployment concern.

## Ownership boundaries

- BetterAuth owns identity, provider linkage, verification records, sessions, OAuth tokens, and opaque auth user IDs.
- The Rust API owns helo domain identity linkage and business data such as conversations, messages, and workspace configuration.
- Mailbox-connection and Gmail ingestion token access are deliberately designed around the auth service as token owner; do not read `auth.account` directly or copy OAuth client credentials into this service.

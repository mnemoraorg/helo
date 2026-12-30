# helo-auth

Standalone BetterAuth authentication service for helo. Hono owns HTTP routing and CORS; BetterAuth owns Google sign-in identity linkage, browser sessions, verification records, and opaque auth user IDs.

## Development

From the repository root:

```bash
bun dev
```

Or run only the auth service from this directory:

```bash
bun dev
```

Copy `.env.example` to `.env` and fill in the hosted PostgreSQL `DATABASE_URL`, a random `BETTER_AUTH_SECRET` of at least 32 characters, and the Google OAuth client credentials. The health endpoint is available at `http://localhost:50081/api/v1/health`.

## Database migrations

BetterAuth tables live in the PostgreSQL `auth` schema. Run migrations explicitly — they never run automatically at startup:

```bash
bun run db:migrate
```

## Testing

From the repository root through Turborepo:

```bash
bun run test
```

Or run only the auth tests from this directory:

```bash
bun test
```

## Logging

The access log emits one privacy-safe line per request with the request ID, method, path without query string, status, and duration. It never logs cookies, authorization headers, request bodies, OAuth tokens, or credentials.

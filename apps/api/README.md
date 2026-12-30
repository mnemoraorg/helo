# helo-api

Rust/Axum application for helo's main business API. AI-engineering concerns (classification, drafting, retrieval, evaluation) live separately in `apps/ai`.

## Development

From the repository root:

```bash
bun dev
```

Or run only the API from this directory:

```bash
cargo run
```

The health endpoint is available at `http://localhost:50080/api/v1/health`.

## Database

Migrations are explicit and never run automatically at startup:

```bash
cargo run --bin migrate
```

## Testing

From the repository root through Turborepo:

```bash
bun run test
```

Or run only the API tests from this directory:

```bash
cargo test
```

Integration tests boot an isolated embedded PostgreSQL; no Docker or external database is required.

## Logging

The request logger emits one safe structured line per request with the request ID, method, path without query string, status, and latency. Incoming `x-request-id` values are propagated to responses and forwarded to the auth service so one caller request can be correlated across services.

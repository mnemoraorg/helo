---
description: "Helo API structure, runtime, ownership, and safety rules"
trigger: glob
globs: "apps/api/**"
---

# API structure rules

The API is a Rust/Axum service using PostgreSQL and Diesel. It owns helo's main business endpoints and domain data. AI-engineering concerns (classification, drafting, retrieval, evaluation, workers) belong to the Python service in `apps/ai`, not here.

## Operation naming

- Collection operations are `get_all_<things>` — in repository files (`get_all_threads_for_owner.rs`), functions, and route handlers (`get_all.rs` / `get_all_conversations`). Single-resource operations are `get_<thing>`.
- Do not use `list_` in helo's own domain, repositories, or routes: a bare plural `get_<things>` differs from the single getter by one letter and misreads, so the collection always carries `all`.
- Exception: outbound clients under `src/adapters/<service>/` keep the provider's own operation vocabulary (`list_threads` mirroring Gmail's `users.threads.list`) so adapter code stays traceable to provider documentation.

## Runtime and layout

```text
apps/api/
├── Cargo.toml                 # Rust dependencies and package config
├── Cargo.lock                 # Locked Rust dependency versions
├── package.json               # Thin scripts for Turborepo
├── .env.example               # Safe configuration example
├── config/                    # Environment-backed application, CORS, and DB config
├── src/
│   ├── main.rs                # Loads config, creates the optional DB pool, starts server
│   ├── lib.rs                 # Builds the Axum Router for tests and runtime
│   ├── error/                 # Error taxonomy in mod.rs, HTTP rendering in response.rs
│   ├── middleware/            # Request logging and shared HTTP middleware
│   ├── state.rs               # Shared AppState passed to handlers
│   ├── db/                    # Shared PostgreSQL pool and blocking connection helper
│   ├── adapters/<service>/    # Outbound integration clients (auth service, Gmail, ...)
│   ├── domain/<feature>/      # Helo feature rules, repositories, and services
│   ├── extractors/            # Axum request extractors (identity, tenant, pagination)
│   └── routes/                # Thin Axum HTTP/JSON handlers
│       └── v1/                # Versioned feature routers, DTOs, and handlers
└── tests/
    ├── unit.rs                # Unit test module entrypoint
    ├── unit/                  # Unit tests mirroring production ownership
    ├── integration.rs         # Integration test module entrypoint
    └── integration/           # PostgreSQL repository and end-to-end HTTP tests
```

This tree documents placement, not a checklist. Add a directory with its first real file; do not create empty feature, domain, model, or schema directories for symmetry.

## Module responsibilities

- **`config/`:** Owns environment-backed configuration. Routes and services should use typed config rather than reading environment variables directly.
- **`main.rs` + `lib.rs`:** `main.rs` boots configuration, the optional PostgreSQL pool, and the TCP listener. `lib.rs` builds and exports the router so tests can exercise the app without binding a port.
- **`state.rs`:** Holds dependencies shared by handlers. Add state only when a real feature needs it.
- **`domain/<feature>/`:** Owns helo feature rules, pure validation, repositories, and service operations. Keep pure domain code independent of Axum/HTTP types; services coordinate repositories and transactions.
- **`db/`:** Owns shared PostgreSQL infrastructure. Add Diesel schema and persistence models only with the first real schema-backed feature.
- **`routes/`:** Owns thin handlers and request/response DTOs. Versioned feature code belongs under `routes/v1/<feature>/`. Keep raw SQL and business rules out of handlers.
- **`extractors/`:** Owns axum request extractors — inbound request-pipeline units that resolve identity, tenant context, pagination, and similar request-scoped inputs before handlers run. Extractors may call adapters but never contain business rules.
- **`adapters/<service>/`:** Owns outbound integration clients — HTTP or protocol adapters for external services (`adapters/auth/` for the auth service, `adapters/gmail/` for the Gmail API, `adapters/cloudflare/r2/` for object storage). Adapters own the wire details: endpoints, payloads, retries, timeouts. They expose narrow typed interfaces that `domain/` consumes; domain code never builds HTTP requests itself. Group by external service, never by technical kind.
- **`tests/`:** Keeps Rust tests under `apps/api/tests/`, mirroring feature and route ownership.

## Backbone files and areas

- Loose files at the `src/` root are the crate backbone: `main.rs` is the entrypoint, `lib.rs` is composition, `state.rs` holds shared dependencies. Directories are areas containing multiple related files.
- A single cohesive file stays flat; do not wrap it in a directory for symmetry. A file earns a directory when it mixes independent responsibilities or grows multiple files' worth of one responsibility.

## Error ownership

- `src/error/` owns the crate-level error contract. `mod.rs` is the taxonomy: the `AppError` variants describing what can go wrong. `response.rs` is the rendering: HTTP status mapping, the envelope shape, and error logging.
- Adding an error variant is taxonomy work; changing the envelope, statuses, or error logging is rendering work. Keep them in their respective files.
- Feature-specific error detail lives with its feature in `domain/<feature>/` and converts into `AppError` at the feature boundary. Do not leak Diesel, reqwest, or transport error types into feature logic, and do not invent parallel per-feature HTTP error types.

## Routing and ownership

- Helo's HTTP contract is versioned from the start: every public endpoint lives under `/api/v1/`, including the health check.
- Put versioned handlers under `src/routes/v1/<feature>/`; route ownership follows the feature/domain, not necessarily the URL prefix.
- Give a route feature a `mod.rs`, a `dto.rs`, and operation-named handler files when it has real endpoints. Do not create empty feature folders.
- Mount version routers in `routes/v1/mod.rs`. Update the Postman contract resources when the HTTP contract changes.
- Mirror route ownership in `tests/unit/routes/v1/<feature>_test.rs`.

## Error and logging contract

- Errors use helo's global envelope: `{ "error": { "code", "message", "details?" } }`. Successful responses are not globally wrapped.
- The request logger emits one structured line per request with the request id, method, path without query string, status, and latency. Never log query strings, bodies, cookies, authorization headers, provider keys, customer messages, or personal data.
- `x-request-id` is generated when absent, propagated to responses, and forwarded to the auth service so one caller request correlates across services.

## Safety

- Treat customer-support data as sensitive. Never commit or log secrets, credentials, provider tokens, customer messages, or personal data.
- Do not create speculative endpoints, features, or abstractions beyond approved scope.

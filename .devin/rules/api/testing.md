---
description: "Helo API testing rules. Apply when writing, changing, or running Rust unit, integration, repository, migration, or HTTP tests."
trigger: model_decision
---

# API testing rules

Keep Rust tests under `apps/api/tests/`, mirroring `src/`; do not place `#[cfg(test)]` test modules inside production `src/` files.

## Placement

```text
apps/api/tests/
├── unit.rs
├── unit/
│   ├── auth/<file>_test.rs
│   └── routes/
│       ├── health_test.rs
│       └── v1/<feature>_test.rs
├── integration.rs
└── integration/               # PostgreSQL repository and end-to-end HTTP tests
```

- `tests/unit.rs` and `tests/integration.rs` declare nested test modules so Cargo discovers them.
- Keep unit tests fast and independent of live PostgreSQL or external services; mock the auth service with a local Axum server when testing session behavior.
- Mirror feature ownership in route-test paths. A handler's URL prefix does not determine where its test belongs.
- Keep PostgreSQL repository and migration tests under `tests/integration/`. They boot an isolated embedded PostgreSQL through `postgresql_embedded`; no Docker or external database is required, and tests must never target the hosted database.

## Checks

Run from `apps/api/` or through the workspace package scripts:

- `cargo fmt --all -- --check`
- `cargo check --all-targets`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test`

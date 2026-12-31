---
description: "Helo API persistence rules. Apply when changing database configuration, migrations, Diesel models, repositories, queries, indexes, or persistence boundaries."
trigger: model_decision
---

# API persistence rules

Follow the cross-service database rules in [`../database.md`](../database.md). This file adds API-specific Diesel and repository boundaries.

## Diesel models and queries

- Use Diesel's typed query DSL for PostgreSQL queries. `src/db/schema/` declares queryable tables and columns; it is not the source of database migrations or index definitions.
- Keep persistence structs under `src/db/models/`, one model per file, named for the represented entity. Name persistence types `*Model` and keep conversions to and from domain models there.
- Put feature-specific Diesel operations under `src/domain/<feature>/repository/`, with one file per operation. Repositories perform queries; domain services own business rules and coordinate transactions.
- Run synchronous Diesel work through `db::with_connection` on Tokio's blocking pool.

## Schema changes and naming

- Make every table, column, constraint, or index change in a new, versioned Diesel migration under `apps/api/migrations/`. Do not edit a migration that may already have been applied.
- Run migrations explicitly with `cargo run --bin migrate`; API startup must not run migrations. Validate a migration chain against an isolated test database before relying on it.
- Use explicit, self-describing foreign-key column names. Prefer names that identify both the referenced entity and its owning business/domain over ambiguous names such as `user_id` when more than one user concept exists.

## Indexes

- Derive indexes from repository query patterns and integrity requirements. Inspect filters, joins, ordering, and constraints when adding a model or changing a query.
- Match composite index columns and order to the access path. Consider partial indexes for recurring predicates.
- PostgreSQL does not automatically index the referencing side of foreign keys. Add those indexes when lookups or parent deletes/updates need them. Primary keys and unique constraints already create indexes, so avoid duplicates.
- Avoid indexing every column: indexes use storage and add write and maintenance cost. Verify candidate indexes with `EXPLAIN`; use `EXPLAIN (ANALYZE, BUFFERS)` only for safe read queries on representative data. Use plain `EXPLAIN` for statements that modify data.

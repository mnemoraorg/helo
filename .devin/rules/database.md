---
description: "Helo cross-service database schema, naming, and migration rules. Apply when designing or changing any PostgreSQL schema, migration, table, column, constraint, index, or ORM/framework field mapping."
trigger: model_decision
---

# Database rules

These rules apply to every helo database schema, including schemas owned by application services and schemas managed by frameworks such as BetterAuth.

## Naming

- Use lowercase `snake_case` for database table, column, constraint, and index names.
- Avoid quoted mixed-case identifiers such as `"lastRequest"`; they are easy to mistype and inconsistent with PostgreSQL conventions.
- Map camelCase application or framework fields to snake_case database columns, such as `createdAt` → `created_at` and `lastRequest` → `last_request`.
- When a framework generates schema objects, configure its supported field/model mappings so the physical database names remain snake_case.
- If a framework cannot map a nonconforming generated name, document the exception in the owning service's rule before accepting it.
- Prefix channel-specific tables with their channel (`email_threads`, `email_messages`, `email_attachments`, `email_mailboxes`). Message-shaped concepts multiply in a support product — internal notes, future chat or SMS channels — so bare names like `messages` become ambiguous fast.

## Ownership and migrations

- Each database schema has one owning service. The `auth` schema is owned by `apps/auth`; the `helo` schema is owned by `apps/api`. Other services may reference only the contracts explicitly approved for them.
- Apply ordinary schema changes through the owning service's explicit migration path. If a framework cannot express a required correction, use a narrow reviewed corrective migration and document why.
- Do not run migrations automatically at application startup.
- Validate migrations against a non-production or explicitly approved target before relying on them.
- Never use production-like data or credentials in examples, tests, or documentation.

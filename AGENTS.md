# Helo repository instructions

## Scope and routing

These instructions apply across the repository. More specific rules in `.devin/rules/` take precedence when their activation conditions match.

- Follow [`.devin/rules/workflow/baseline.md`](.devin/rules/workflow/baseline.md) for baseline implementation and verification behavior; specialized workflow rules in `.devin/rules/workflow/` activate for branching, delivery, promotion, and service-lifecycle tasks.
- Follow the Plane rules in [`.devin/rules/plane-so/`](.devin/rules/plane-so/) when planning, shaping, creating, auditing, or implementing work tracked in the Helo Plane project (`HLO`).
- Follow [`.devin/rules/turborepo.md`](.devin/rules/turborepo.md) for Bun, package, script, and Turborepo configuration work.
- Follow [`.devin/rules/apps/api/structure.md`](.devin/rules/apps/api/structure.md) when working in `apps/api/`; specialized API rules in `.devin/rules/apps/api/` activate for persistence, authentication integration, testing, and Postman contract tasks.
- Follow [`.devin/rules/apps/ai/structure.md`](.devin/rules/apps/ai/structure.md) when working in `apps/ai/`; specialized AI service rules in `.devin/rules/apps/ai/` activate for FastAPI, persistence, integrations, testing, and worker tasks.
- Follow [`.devin/rules/database.md`](.devin/rules/database.md) when designing or changing any database schema, migration, table, column, constraint, index, or framework field mapping.
- Follow [`.devin/rules/apps/auth/structure.md`](.devin/rules/apps/auth/structure.md) when working in `apps/auth/`.
- Follow [`.devin/rules/data-access.md`](.devin/rules/data-access.md) when working in any client-facing application (`apps/app/` today, and any future frontend); it governs the `api/` and `hooks/` data-access layers shared by all of them.
- Follow [`.devin/rules/ui.md`](.devin/rules/ui.md) when writing or editing component markup in any frontend app or `packages/ui-w`.
- Follow [`.devin/rules/component-structure.md`](.devin/rules/component-structure.md) when creating or moving component files or directories in any frontend app.
- Follow [`.devin/rules/comments.md`](.devin/rules/comments.md) when writing or editing code anywhere in the repository; code carries no comments by default.
- Follow [`.devin/rules/apps/web/structure.md`](.devin/rules/apps/web/structure.md) when working in `apps/web/`.
- Read [`.docs/devin.md`](.docs/devin.md) when changing how Devin rules, skills, or documentation are organized.
- Read [`.docs/port.md`](.docs/port.md) before adding, moving, or removing local application or service listeners.
- `.devin/skills/icm-architect/` is available for designing or restructuring agent-readable process and knowledge workspaces. Use it only when the user asks for that kind of workspace or the task clearly matches it.

## Product direction

Helo is intended to be an open-source, self-hostable customer-support platform that reduces repetitive inbox work with intelligent, knowledge-driven responses. Treat customer messages, support history, customer identity, and provider credentials as sensitive.

## Repository map

- `apps/app/` — Next.js customer-facing application; the product's primary UI, using the shared `api/` + `hooks/` data-access architecture.
- `apps/api/` — Rust/Axum application for `helo-api`, the main business API using PostgreSQL and Diesel, exposed to Turborepo through a thin `package.json` adapter.
- `apps/ai/` — uv-managed FastAPI application for `helo-ai`, the AI-engineering service, exposed to Turborepo through a thin `package.json` adapter.
- `apps/auth/` — standalone Bun/Hono BetterAuth authentication service for `helo-auth`.
- `packages/` — shared TypeScript, ESLint, and UI packages inherited from the Turborepo scaffold.
- `.devin/rules/` — Devin-native modular behavior rules.
- `.devin/skills/` — repository-local Devin skills.
- `.docs/` — stable product, engineering, and agent-configuration reference material.

This repository is an early scaffold. Starter-template files and documentation may describe applications that no longer exist; inspect the actual tree before acting.

## Engineering rules

- Use Bun for JavaScript/TypeScript workspace operations and uv for Python operations.
- Inspect existing code, package scripts, and nearby patterns before editing. Reuse existing dependencies and conventions.
- Prefer the smallest complete change. Do not create speculative directories, packages, abstractions, or placeholder features.
- Preserve unrelated working-tree changes. Never commit secrets, `.env` files, credentials, build output, generated output, dependency directories, or local state.

## Verification

Run the narrowest relevant checks for each change and report the results. For documentation-only changes, check the changed documentation rather than running application builds.

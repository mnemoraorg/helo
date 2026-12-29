---
description: "Helo API service rules"
trigger: glob
globs: "apps/api/**"
---

# API service rules

## Runtime and tooling

- `apps/api/` is a uv-managed Python application named `helo-api`.
- Python `>=3.14` is required; `.python-version` pins `3.14`.
- Use `uv` for Python environment, dependency, and run operations. Prefer `uv add` for dependencies instead of editing `pyproject.toml` dependency arrays by hand.
- The project was initialized with `--no-package`; do not add a build backend or package layout unless the user explicitly asks for distributable packaging.
- Flask is the chosen HTTP framework.
- Treat customer-support data as sensitive. Never commit or log secrets, credentials, provider tokens, customer messages, or personal data.

## Application structure

Use the flat application layout inside `apps/api/`. Do not introduce a top-level `helo_api/` package or `src/` layout unless the user explicitly revisits that decision.

Because there is no top-level import package, run Python, Flask, test, and worker commands with `apps/api/` as the working directory, and make deployment entrypoints do the same. Add `__init__.py` to importable Python directories; do not rely on namespace-package behavior for application code.

```text
apps/api/
├── pyproject.toml
├── .python-version
├── main.py          # create_app() and Flask entrypoint
├── config/          # environment and configuration loading
├── core/            # shared technical/cross-cutting utilities
├── db/              # database infrastructure and migrations
├── ext/             # Flask extension instances and initialization
├── modules/         # feature/domain modules
├── routes/          # versioned Flask HTTP layer
├── tests/           # unit, integration, and e2e tests
└── workers/         # background automation jobs
```

## Placement rules

- `main.py` owns `create_app()` and application composition. Keep it small: create the Flask app, load configuration, initialize extensions, register routes, and register error handlers.
- `config/` owns environment parsing, settings validation, and configuration objects. Feature code should not read `os.environ` directly.
- `core/` owns shared technical utilities such as API errors, response helpers, security helpers, logging, and request context. Do not put feature business logic in `core/`.
- `db/` owns database connection/session setup, shared database base objects, migration configuration, and migrations. Do not centralize feature-owned models here.
- `ext/` owns Flask extension instances and their initialization. Use it to avoid circular imports between `main.py`, routes, and modules.
- `modules/` owns feature/domain code. Keep business rules here rather than in routes.
- `routes/` owns Flask blueprints, request parsing, response serialization, HTTP status codes, and API versioning. Keep route functions thin.
- `workers/` owns background automation jobs. Workers should reuse services from `modules/` rather than duplicating business logic.
- `tests/` owns the test suite. Prefer testing services as unit tests and HTTP behavior as integration tests.

## Feature modules

Use feature-first modules under `modules/`. A feature may grow into this shape:

```text
modules/<feature>/
├── __init__.py
├── models.py       # feature-owned domain/data models, including ORM models when needed
├── schemas.py      # request/response validation and serialization schemas
├── service.py      # business workflows and use cases
└── repository.py   # persistence queries for the feature
```

Do not create empty feature files or directories for symmetry. Add each file when the feature has real code for it.

Feature-owned database/ORM models live in `modules/<feature>/models.py`, not in a centralized `db/models.py`. `db/` is for shared persistence infrastructure and migrations.

## HTTP layer

Version API routes from the start:

```text
routes/
├── __init__.py     # register_routes(app)
└── v1/
    ├── __init__.py
    └── health.py
```

Expose routes under `/api/v1/...`. Route modules should validate input, call feature services, serialize output, and return appropriate HTTP responses. They should not own business rules or directly implement support automation logic.

## Dependencies and boundaries

- `routes/` may import feature services and schemas.
- Feature services may import domain models, repository boundaries, and provider interfaces.
- Feature services should not depend on Flask request/response objects.
- `workers/` may depend on services, not the other way around.
- Keep external provider implementations behind clear boundaries once integrations are introduced.

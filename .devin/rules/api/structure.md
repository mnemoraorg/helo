---
description: "Helo API structure, runtime, ownership, and safety rules"
trigger: glob
globs: "apps/api/**"
---

# API structure rules

## Runtime and layout

- `apps/api/` is a uv-managed Python application named `helo-api`.
- Python `>=3.14` is required; `.python-version` pins `3.14`.
- Flask is the chosen HTTP framework.
- Use `uv` for Python environment, dependency, and run operations. Prefer `uv add` for dependencies instead of editing `pyproject.toml` dependency arrays by hand.
- The project uses `--no-package`. Do not add a build backend, top-level `helo_api/` package, or `src/` layout unless the user explicitly revisits those decisions.
- Run Python, Flask, test, and worker commands with `apps/api/` as the working directory, and make deployment entrypoints do the same.
- Add `__init__.py` to importable Python directories; do not rely on namespace-package behavior for application code.
- Treat customer-support data as sensitive. Never commit or log secrets, credentials, provider tokens, customer messages, or personal data.

## Owned structure

Use the flat application layout:

```text
apps/api/
├── main.py       # create_app() and application composition
├── config/       # environment and configuration loading
├── core/         # shared technical utilities
├── db/           # database infrastructure and migrations
├── ext/          # Flask extension instances and initialization
├── modules/      # feature/domain modules and business logic
├── routes/       # versioned Flask HTTP layer
├── tests/        # unit, integration, and e2e tests
└── workers/      # background automation jobs
```

## Baseline boundaries

- `main.py` owns `create_app()` and composition only: create the Flask app, load configuration, initialize extensions, register routes, and register error handlers.
- `config/` owns environment parsing and settings validation. Feature code should not read `os.environ` directly.
- `core/` owns shared technical utilities such as API errors, response helpers, security helpers, logging, and request context. Do not put feature business logic in `core/`.
- `modules/` owns feature/domain code and business rules.
- `routes/` owns thin HTTP endpoints and API versioning.
- `workers/` owns background automation jobs and reuses services from `modules/`.
- Do not create empty feature files or directories for symmetry. Add files when real code needs them.

---
description: "Helo AI service structure, runtime, ownership, and safety rules"
trigger: glob
globs: "apps/ai/**"
---

# AI service structure rules

## Operation naming

- Follow the same vocabulary as the rest of the workspace: collection operations are `get_all_<things>`, single-resource operations are `get_<thing>`, and `list_` is not used for helo's own endpoints or domain functions.
- Exception: outbound integration clients keep the provider's own operation names so they trace to provider documentation.

## Runtime and layout

- `apps/ai/` is a uv-managed Python application named `helo-ai`.
- Python `>=3.14` is required; `.python-version` pins `3.14`.
- FastAPI is the chosen HTTP framework.
- Use `uv` for Python environment, dependency, and run operations. Prefer `uv add` for dependencies instead of editing `pyproject.toml` dependency arrays by hand.
- The project uses `--no-package`. Do not add a build backend, top-level `helo_api/` package, or `src/` layout unless the user explicitly revisits those decisions.
- `apps/ai/package.json` is only a thin Turborepo task adapter that invokes `uv`. Do not use it for Python dependencies; Python dependencies belong in `pyproject.toml` and `uv.lock`.
- Run Python, FastAPI, test, and worker commands with `apps/ai/` as the working directory, and make deployment entrypoints do the same.
- Add `__init__.py` to importable Python directories; do not rely on namespace-package behavior for application code.
- Treat customer-support data as sensitive. Never commit or log secrets, credentials, provider tokens, customer messages, or personal data.

## Owned structure

Use the flat application layout:

```text
apps/ai/
├── package.json  # Turborepo task adapter
├── main.py       # create_app() and application composition
├── config/       # environment and configuration loading
├── core/         # shared technical utilities
├── db/           # database infrastructure and migrations
├── ext/          # FastAPI runtime wiring and external-service adapters
├── modules/      # feature/domain modules and business logic
├── routes/       # versioned FastAPI HTTP layer
├── tests/        # unit, integration, and e2e tests
└── workers/      # background automation jobs
```

## Baseline boundaries

- `main.py` owns `create_app()` and composition only: create the FastAPI app, load configuration, wire runtime dependencies, register routers, and register error handlers.
- `config/` owns environment parsing and settings validation. Feature code should not read `os.environ` directly.
- `core/` owns shared technical utilities such as API errors, response helpers, security helpers, logging, and request context. Do not put feature business logic in `core/`.
- `ext/` owns FastAPI runtime wiring such as lifespan, middleware, dependency providers, and construction of shared external-service clients. Keep business rules out of `ext/`.
- Within `ext/`, keep middleware implementations in `ext/middleware/`, exception handlers in `ext/exceptions/`, and registration/composition in each package's `__init__.py`.
- `modules/` owns feature/domain code and business rules. Feature services should not depend on FastAPI request or response objects.
- `routes/` owns thin HTTP endpoints, `APIRouter` composition, and API versioning.
- `workers/` owns background automation jobs and reuses services from `modules/`.
- Do not create empty feature files or directories for symmetry. Add files when real code needs them.

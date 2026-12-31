---
description: "Helo AI service FastAPI HTTP rules. Apply when changing main.py, FastAPI app composition, routes, routers, versioning, request parsing, response models, dependencies, middleware, or API error handling."
trigger: model_decision
---

# AI service FastAPI HTTP rules

## Application composition

- Keep `create_app()` in `main.py` small and explicit.
- Construct shared runtime dependencies and external-service clients through `ext/` rather than constructing them inside route or feature modules.
- Register routers through a single route registration function.
- Register API exception handlers centrally rather than duplicating response construction in endpoints.
- Use FastAPI dependency injection for settings, database resources, and services where it removes duplication; do not create abstraction layers only for symmetry.

## Versioned routes

Version API routes from the start:

```text
routes/
├── __init__.py     # register_routes(app)
└── v1/
    ├── __init__.py # v1 APIRouter composition
    └── health.py
```

Expose endpoints under `/api/v1/...` using `APIRouter` composition.

## Logging

- Use the application access logger for request logs. It may log request IDs, methods, paths without query strings, statuses, safe error codes, and durations.
- Never log request or response bodies, full query strings, authorization headers, cookies, provider keys, validation input values, customer messages, or personal data.
- Disable uvicorn's duplicate access log with `--no-access-log` in run commands so raw query strings are not logged outside the application logger.
- Log unexpected exception tracebacks only in server-side error logs and correlate them to access logs with the same request ID.

## Endpoint boundaries

Route functions should only:

1. declare and validate input through typed parameters or Pydantic schemas
2. call the appropriate feature service
3. serialize output through response models
4. return the correct HTTP status and response shape

Route modules should not own business rules, support automation decisions, or provider logic. Feature services should not depend on FastAPI `Request` or `Response` objects.

Prefer one consistent JSON error shape: `{ "error": { "code", "message", "details?" } }`. Do not expose exception internals, secrets, or submitted validation input values in error responses. Keep feature input/output schemas in the owning module under `modules/<feature>/schemas.py` unless they are purely transport-specific.

When changing a public endpoint contract, update the native Postman resources in the same change; follow the [Postman rules](postman.md).

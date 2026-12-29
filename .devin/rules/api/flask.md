---
description: "Helo Flask HTTP rules. Apply when changing main.py, Flask app composition, routes, blueprints, versioning, request parsing, responses, or API error handling."
trigger: model_decision
---

# Flask HTTP rules

## Application composition

- Keep `create_app()` in `main.py` small and explicit.
- Initialize Flask extensions through `ext/` rather than constructing them inside route or feature modules.
- Register routes through a single route registration function.
- Register API error handlers centrally rather than duplicating response construction in endpoints.

## Versioned routes

Version API routes from the start:

```text
routes/
├── __init__.py     # register_routes(app)
└── v1/
    ├── __init__.py
    └── health.py
```

Expose endpoints under `/api/v1/...`.

## Endpoint boundaries

Route functions should only:

1. parse and validate input
2. call the appropriate feature service
3. serialize output
4. return the correct HTTP status and response shape

Route modules should not own business rules, support automation decisions, or provider logic. Feature services should not depend on Flask request or response objects.

Prefer one consistent JSON response/error shape. When validation or serialization is introduced, keep feature schemas in the owning module under `modules/<feature>/schemas.py` unless they are purely transport-specific.

---
description: "Helo Postman contract rules. Apply when adding or changing HTTP endpoints, native Postman resources, request examples, or API documentation."
trigger: model_decision
---

# Postman rules

## Source of truth

- Helo's public, versioned HTTP contract and runnable examples live in `postman/collections/-v1/`. Keep that collection synchronized with implemented routes in `apps/api/`.
- `.postman/resources.yaml` registers the `postman/` directory in Postman Local View. Keep collection, folder, request, and response-example files in this resource tree.
- FastAPI's generated OpenAPI documentation is useful, but do not treat a generated export as a replacement for the curated native Postman resources unless the user explicitly changes this decision.
- Do not publish resources to a cloud Postman workspace or run requests against non-local/production targets unless explicitly authorized.

## Resource layout and route naming

Postman resource directories use a leading `-` to represent a resource name beginning with `/`:

```text
postman/collections/-v1/
├── .resources/definition.yaml            # collection name: /v1
├── -health.request.yaml                  # request name: /health
└── -<family>/
    ├── .resources/definition.yaml        # folder name: /<family>
    └── -<segment>.request.yaml           # request name: /<segment>
```

Folders organize requests; they do not construct the request URL. Each request must state its complete URL using the service host variable and versioned path. `host-api` is the API service root ending in `/api`, so `{{host-api}}/v1/health` calls `/api/v1/health` locally when `host-api` is `http://localhost:50080/api`.

Keep the collection named `/v1`, folders named for route families, and requests named for their final route segment. Put new versioned requests in the existing collection rather than creating duplicate collections for individual endpoints.

## What every request must document

For each public, versioned endpoint being introduced or changed, add or update its native `.request.yaml` file in the same change as the route:

- State the purpose, expected caller, authentication requirement, and important behavior in `description`.
- Include the exact HTTP method and full URL, `Accept` and `Content-Type` headers when applicable, and any query or path parameters.
- Include a body for operations that accept one. Use Postman variables for local credentials or private input; explain required and optional fields and relevant constraints in the description.
- Set authentication deliberately. Do not save real cookies, bearer tokens, provider keys, service tokens, or credentials in collection resources.
- Add saved response examples for successful responses and each important documented error status. Match the implemented HTTP status, JSON shape, stable error shape, and response body exactly. Every API resource answers the uniform envelope `{ data, errors, pagination? }`: `data` is the payload (the object for single-resource endpoints, the array for collections), `errors` is always present and empty on success, and `pagination` appears only on endpoints that paginate. Error responses carry `data: null` with `errors` holding machine-readable `{code, message}` entries.
- Use synthetic example data only. Prefer `example.test` addresses, synthetic identifiers, and redacted placeholders. Never save real customer messages, support history, personal data, provider responses containing customer data, passwords, session tokens, cookies, or provider keys.

## Current endpoint notes

- `GET {{host-api}}/v1/health`: unauthenticated health check; no request body. It confirms that the API process can serve requests and returns `{"status":"ok","service":"helo-api"}`. It is process liveness only and does not verify PostgreSQL, the auth service, or any other dependency. As infrastructure rather than an API resource, it is the one endpoint that does not answer in the envelope.
- `GET {{host-api}}/v1/me`: provisions and returns the caller's domain user.
- `GET {{host-api}}/v1/threads`: keyset-paginated infinite-scroll stream; `limit` (1-100, default 25) and opaque `cursor` query parameters; malformed cursors return 400 `bad_request`.
- `GET {{host-api}}/v1/threads/:thread_id`: one thread with chronological messages and attachment metadata; another user's thread returns 404 rather than revealing existence.
- `GET {{host-api}}/v1/sync`: sync state — `never_synced`, `syncing` with live counts, or `idle`.
- `POST {{host-api}}/v1/sync`: kicks a background discovery+sync pass for the caller; always 202, repeats collapse into the in-flight pass.

## Editing and verification

1. Verify the route, request validation, authentication, response status, and response shape in the owning API implementation and tests; do not infer the contract from a frontend or generated schema alone.
2. Update the request file and its saved examples under that request's corresponding `.resources/<request>.resources/examples/` directory. Update folder definitions only when display names or descriptions change.
3. Keep local hosts and test credentials in a gitignored Postman environment. The committed resource tree contains variable references only.
4. Validate the local collection with `postman collection lint postman/collections/-v1` and registered resources with `postman workspace lint` when the Postman CLI is available.

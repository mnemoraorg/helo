# helo-api

FastAPI application for helo's support-automation backend.

## Development

From the repository root:

```bash
bun dev
```

Or run only the API from this directory:

```bash
uv run uvicorn main:app --no-access-log --reload --port 50080
```

The health endpoint is available at `http://localhost:50080/api/v1/health`.

## Logging

The application access logger emits one safe line per request with the request ID, method, path without query string, status or error code, and duration. Uvicorn's built-in access log is disabled in local run commands so raw query strings are not duplicated into logs.

## Testing

From the repository root through Turborepo:

```bash
bun run test
```

Or run only the API tests from this directory:

```bash
uv run pytest
```

Do not use Bun's built-in `bun test` command for the Python API suite.

## API contract

The native Postman resources in [`postman/collections/-v1/`](../../postman/collections/-v1/) document the versioned HTTP contract and runnable examples. Follow the [Postman authoring rules](../../.devin/rules/api/postman.md) when adding or changing endpoints.

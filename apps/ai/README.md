# helo-ai

FastAPI application for helo's AI-engineering service: classification, drafting, retrieval, evaluation, and support-automation workers.

## Development

From the repository root:

```bash
bun dev
```

Or run only the AI service from this directory:

```bash
uv run uvicorn main:app --no-access-log --reload --port 50082
```

The health endpoint is available at `http://localhost:50082/api/v1/health`.

## Logging

The application access logger emits one safe line per request with the request ID, method, path without query string, status or error code, and duration. Uvicorn's built-in access log is disabled in local run commands so raw query strings are not duplicated into logs.

## Testing

From the repository root through Turborepo:

```bash
bun run test
```

Or run only the AI service tests from this directory:

```bash
uv run pytest
```

Do not use Bun's built-in `bun test` command for the Python suite.

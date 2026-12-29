# helo-api

FastAPI application for helo's support-automation backend.

## Development

From the repository root:

```bash
bun dev
```

Or run only the API from this directory:

```bash
uv run uvicorn main:app --reload --port 8000
```

The health endpoint is available at `http://localhost:8000/api/v1/health`.

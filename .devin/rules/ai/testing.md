---
description: "Helo AI service testing rules. Apply when writing, changing, or running unit, integration, or e2e tests."
trigger: model_decision
---

# AI service testing rules

- Keep tests under `apps/ai/tests/`, organized by unit, integration, and e2e responsibility.
- Prefer unit tests for feature services, policies, and pure business logic.
- Prefer integration tests for FastAPI routers, request validation, response models, database behavior, and provider adapters.
- Reserve e2e tests for critical support-automation flows.
- Do not use real customer messages, credentials, provider tokens, or personal data in tests.
- Test behavior rather than implementation details.
- Keep test fixtures and factories close to the tests that use them.
- Run the full API test suite directly with `cd apps/ai && uv run pytest`.
- Run a narrow test file with `cd apps/ai && uv run pytest tests/test_initialization.py` (replace the filename as needed).
- Through Turborepo, run `bun run test` from the repository root; do not use Bun's built-in `bun test` command for the API suite.

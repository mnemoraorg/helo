---
description: "Helo API testing rules. Apply when writing, changing, or running unit, integration, or e2e tests."
trigger: model_decision
---

# API testing rules

- Keep tests under `apps/api/tests/`, organized by unit, integration, and e2e responsibility.
- Prefer unit tests for feature services, policies, and pure business logic.
- Prefer integration tests for FastAPI routers, request validation, response models, database behavior, and provider adapters.
- Reserve e2e tests for critical support-automation flows.
- Do not use real customer messages, credentials, provider tokens, or personal data in tests.
- Test behavior rather than implementation details.
- Keep test fixtures and factories close to the tests that use them.
- Once a test runner is introduced, document the exact narrow and full test commands here.

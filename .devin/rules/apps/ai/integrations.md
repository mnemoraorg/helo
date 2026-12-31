---
description: "Helo AI service external integration and LLM provider rules. Apply when changing OpenRouter, Pydantic AI, Google APIs, OAuth, provider credentials, model routing, or customer-data processing by external services."
trigger: model_decision
---

# AI service integration rules

## LLM providers

- OpenRouter is the initial LLM provider direction. Use `pydantic-ai-slim[openrouter]`; do not add Anthropic or `pydantic-ai-slim[anthropic]` unless the user explicitly chooses Anthropic.
- Keep provider selection, model IDs, API keys, and routing options in validated settings from `config/`; do not hardcode them in feature logic.
- Construct Pydantic AI agents and provider clients behind a small integration boundary in `ext/` or a feature-owned adapter. Business services should depend on the narrow capability they need, not on provider-specific objects.
- Treat prompts, support history, customer messages, generated drafts, and provider responses as sensitive. Do not log them by default.
- Free and low-cost models may change availability, rate limits, quality, and upstream providers. Handle provider errors and timeouts without exposing sensitive data.
- `pydantic-evals`, `ipykernel`, and `nest-asyncio` are development-only evaluation and notebook tools. Do not import them from runtime API or worker code.
- Before production use, review provider data-retention and routing behavior and expose the strictest appropriate privacy controls through configuration.

## Google APIs

- Use `google-api-python-client` and `google-auth` behind explicit integration boundaries; do not scatter Google client construction across routes or workers.
- Keep OAuth client IDs, secrets, refresh tokens, scopes, and account data in configuration or secret storage, never in source control.
- Request the minimum Google scopes needed for the implemented feature.
- Do not use real customer mailboxes, messages, or credentials in tests.

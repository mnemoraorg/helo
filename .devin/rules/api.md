---
description: "Helo API service rules"
trigger: glob
globs: "apps/api/**"
---

# API service rules

- `apps/api/` is a uv-managed Python application named `helo-api`.
- Python `>=3.14` is required; `.python-version` pins `3.14`.
- Use `uv` for Python environment, dependency, and run operations. Prefer `uv add` for dependencies instead of editing `pyproject.toml` dependency arrays by hand.
- The project was initialized with `--no-package`; do not add a build backend or package layout unless the user explicitly asks for distributable packaging.
- No web framework or service architecture has been chosen yet. Inspect the current files and user requirements before introducing one.
- Keep application code inside `apps/api/`; do not create speculative layers or directories before they have real files.
- Treat customer-support data as sensitive. Never commit or log secrets, credentials, provider tokens, customer messages, or personal data.
- When a real API architecture emerges, update this rule with concrete boundaries and verification commands.

---
description: "Repository baseline workflow, implementation safety, and verification rules"
trigger: always_on
---

# Workflow baseline rules

- Preserve unrelated working-tree changes. Never reset, discard, overwrite, or stage them.
- Prefer the smallest complete change that solves the requested problem.
- Inspect existing files, package scripts, and nearby patterns before editing.
- Use Bun for JavaScript/TypeScript workspace operations and uv for Python operations.
- Run the narrowest relevant checks for each change and report what was run.
- Do not push, open pull requests, publish releases, or deploy unless the user explicitly requests it.
- Never commit secrets, `.env` files, credentials, generated output, dependency directories, or local machine state.

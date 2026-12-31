---
description: "Helo local service lifecycle rules. Apply when starting, restarting, inspecting, or stopping local application servers or worker processes."
trigger: model_decision
---

# Local service lifecycle rules

- Follow [`.docs/port.md`](../../../.docs/port.md) for local development port allocations, and update it in the same change that adds, moves, or removes a listener.
- Before starting or restarting a local service, inspect its port and stop duplicate processes first.
- **Never leave a dev server running when the turn ends.** The user runs `bun dev` (Turborepo, all apps) themselves; a leftover agent-started process holds its port and breaks their next startup with `EADDRINUSE`. This is the most important rule in this file.
- Prefer verifying against the user's already-running dev server when one is up. Only start your own when no server is running and verification requires one.
- If you start a service for verification, kill it immediately after verifying — before reporting back, not "later". Confirm ports are free with `lsof -nP -iTCP:<port> -sTCP:LISTEN`; if one root process owns several services, stop that root process and verify all child ports are released.
- When ending a turn in which any service was started or restarted, state explicitly in the report which ports were confirmed free.
- Do not kill unrelated user processes. If a listener cannot be safely identified or stopped, report it. Processes from other projects (for example collec) can share binary names such as `target/debug/api`; identify helo processes by port or working directory, never by binary name alone.

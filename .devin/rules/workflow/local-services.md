---
description: "Helo local service lifecycle rules. Apply when starting, restarting, inspecting, or stopping local application servers or worker processes."
trigger: model_decision
---

# Local service lifecycle rules

- Follow [`.docs/port.md`](../../../.docs/port.md) for local development port allocations, and update it in the same change that adds, moves, or removes a listener.
- Before starting or restarting a local service, inspect its port and stop duplicate processes first.
- Stop every service started or restarted for the task before finishing. Confirm ports are free with `lsof -nP -iTCP:<port> -sTCP:LISTEN`; if a root process owns several services, stop that root process and verify all child ports are released.
- Do not kill unrelated user processes. If a listener cannot be safely identified or stopped, report it.

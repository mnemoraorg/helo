# Local development ports

These ports are assigned for helo local development. A port is not expected to be listening unless its corresponding application or service is running.

| Service |    Port | Local address            | Configuration            |
| ------- | ------: | ------------------------ | ------------------------ |
| API     | `50080` | <http://localhost:50080> | `apps/api/package.json`  |
| Auth    | `50081` | <http://localhost:50081> | `apps/auth/package.json` |
| AI      | `50082` | <http://localhost:50082> | `apps/ai/package.json`   |

## Port ranges

- `5000X` (`50000` - `50009`) is for client-facing applications and frontends.
- `5008X` (`50080` - `50089`) is for backend and internal HTTP services.

No client-facing application exists yet. When one is added, allocate its development port from `5000X`; `50000` is the natural first allocation unless explicitly changed.

## Allocation rules

- Use only documented ports in committed development scripts and local-service configuration.
- Allocate the lowest available port in the appropriate range unless there is a documented reason to skip it.
- Update this file in the same change that adds, moves, or removes a listener.
- Do not use framework defaults such as `3000`, `5173`, or `8000` in committed helo development scripts.
- Background workers do not need port allocations unless they expose HTTP health, metrics, or control interfaces.

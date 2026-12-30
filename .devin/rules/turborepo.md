---
description: "Bun and Turborepo workspace rules for dependency, script, task, and configuration work"
trigger: model_decision
---

# Turborepo and Bun workspace rules

- This repository is a Bun workspace. Prefer `bun` and `bunx` over `npm`, `npx`, `pnpm`, or `yarn` unless a specific package documents otherwise.
- Inspect the root `package.json`, the relevant workspace `package.json`, and `turbo.json` before running or changing scripts.
- Before changing Turborepo configuration or relying on Turbo CLI behavior, resolve the installed `turbo` package and read its bundled documentation for the installed version.
- Turborepo starter documentation may describe template applications that no longer exist. Inspect the actual repository tree instead of assuming `apps/web` or `apps/docs` exists.
- Prefer targeted Turbo filters for validation when the repository grows, rather than always running every workspace task.
- Add workspace dependencies only when there is a real consumer; do not create packages or folders only for symmetry.
- Non-JavaScript applications join Turborepo through thin workspace `package.json` adapters that invoke their native toolchain. For `apps/ai`, keep the adapter limited to `uv` commands; do not enable Turborepo's experimental native uv workspace support unless the user explicitly chooses that migration. For `apps/api`, keep the adapter limited to `cargo` commands.

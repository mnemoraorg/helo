---
description: "Helo web frontend rules"
trigger: glob
globs: "apps/web/**"
---

# Web frontend rules

- No web application currently exists in `apps/web/`; do not recreate a starter placeholder unless it serves the current product direction.
- When a web app is introduced, inspect its own `package.json` and framework configuration before assuming Next.js, React, or any starter-template convention.
- Prefer TypeScript for frontend code.
- Keep product-specific UI inside the application. Move components into `packages/ui/` only when there is a real shared consumer.
- Use the narrowest relevant lint, typecheck, and test commands for frontend changes.

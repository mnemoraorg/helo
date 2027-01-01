---
description: "Helo design-system usage rules for application UI code. Apply when writing or editing component markup or styles in any frontend app or in packages/ui-w."
trigger: glob
globs: "apps/**/*.tsx"
---

# Design-system usage rules

## Token discipline

- Components consume **semantic tokens only** (`--primary`, `--accent`, `--secondary`, `--muted`, `--ring` and their foregrounds, via utilities like `bg-primary` / `text-muted-foreground`). Never reference canonical branding tokens (`--color-branding-primary`, `--color-branding-accent`) or hardcode brand hexes in component markup — the canonical values are brand assets, the semantic tokens are roles that adapt per mode.
- Dark mode derives a **luminous step** of the primary hue (`color-mix` in oklch) instead of reusing the canonical deep blue, and `--primary-foreground` flips with it — they are one decision, not two. Extend or tune the step in `packages/ui-w/styles/globals.css`, never per-component.
- The accent (`#FF7BD4`) is a **solid color spent deliberately** under a 70/20/10 proportion budget. Do not reintroduce accent alpha-washes for structural surfaces: hover and selection fills are functional, not decorative, and belong to the primary family. `--accent` / `--sidebar-accent` are primary-tinted washes by design.
- Alpha compensation belongs in the color step, not the alpha channel: wash alphas are unified across modes (currently 10%) because each mode's base color is already correct for its surface.

## Shape language

- Content containers follow the radius scale (`rounded-lg` / `rounded-xl`); `rounded-full` is reserved for intrinsically circular elements (switch pills, drag handles, dots, meters). Avatars are containers — they use `rounded-lg` like the app logo, not circles.

## Markup rules

- Always pair border-width utilities with an explicit border-color token: write `border border-border`, `border-b border-border`, `divide-y divide-border`. Never write bare `border` or `border-b` — they fall back to `currentColor` and render as bright high-contrast lines, especially in dark mode.
- Use `overflow-x-clip` rather than `overflow-x-hidden` on layout and page wrappers. `overflow-x-hidden` creates a scroll container, which silently disables `position: sticky` for everything inside it; `clip` clips identically without the side effect.
- Reuse `@repo/ui-w` primitives (Button, Input, Avatar, Menu, …) instead of hand-rolling styled controls; their border, ring, radius, and surface tokens are already correct.

---
description: "Helo component-tree taxonomy: surfaces are plain, kinds are underscored, positions are parenthesized. Apply when creating or moving component files or directories in any frontend app."
trigger: glob
globs: "apps/**/components/**"
---

# Component-tree taxonomy rules

The components tree of every client-facing application classifies each piece by **what kind of thing the directory is**, and the classification is visible in the name itself. There are exactly three tiers, and every directory belongs to precisely one of them:

```text
components/pages/
├── threads/                          # surface — plain name
│   ├── id/                           # nested surface — plain name
│   │   └── _card/message-card.tsx    # kind — underscored
│   ├── _card/thread-card.tsx         # kind — underscored
│   └── _sidebar/
│       ├── threads-sidebar.tsx
│       ├── _button/refresh-threads-button.tsx
│       └── (footer)/sync-progress-footer.tsx   # position — parenthesized
```

## The three tiers

**Surfaces — plain names** (`threads/`, `id/`). A surface directory scopes components to a real place in the product, and its name mirrors the URL segment exactly. The architecture-follows-URL rule holds at every level: routes, endpoints, database tables, and component directories all say the same word the same way. If a piece serves `/threads/[id]` only, it lives under `id/`; if it serves the whole threads surface, it lives at the surface root.

**Kinds — underscored** (`_card/`, `_button/`, `_sidebar/`, `_menu/`). A kind directory is a category of component — what the thing intrinsically **is**. The test: _could this exist somewhere else and still be itself?_ A card lifted out of the sidebar is still a card; a button is a button wherever it renders. Kinds are open categories: they can accumulate variants over time, which is what the directory is for. Design-system types are always kinds — `sidebar`, `menu`, `dialog`, `input` — even when their vocabulary also sounds positional, because the design system recognizes them as reusable types with their own primitives.

**Positions — parenthesized** (`(footer)/`, `(header)/`). A position directory is a slot in its parent's anatomy — where the thing **sits**, not what it is. The test is the inverse of the kind test: a footer lifted out of the bottom of the column is a contradiction — it is only a footer _by virtue of its position_. Positions are singleton slots: there is exactly one footer, the directory will never accumulate variants, and no route will ever point at it.

## Why positions are not kinds

The distinction is semantic, not cosmetic. Positional vocabulary is _relational_ — it describes a piece's place within a parent, the same way HTML's `<header>` and `<footer>` are positional-structural elements while `<button>` is behavioral wherever it appears. This is the taxonomy-level expression of a rule already enforced in markup: positioning belongs to the parent, never to the component — the same reason `ml-auto` lives in the layout rather than inside a reusable button. A component named or filed by its position smuggles placement information into identity; a component filed by kind stays honest about what it is.

The carve-out that keeps this clean: when positional vocabulary is _also_ a design-system kind, the kind wins. `sidebar` is the canonical example — ui-w ships sidebar primitives and a `sidebar` token family, and a sidebar compressed into a mobile drawer is still recognizably itself. So `_sidebar/` is a kind directory and never gets parens. `footer` and `header` have no such primitives — they are pure anatomy — so they are always positions.

## The unified reading

The sigils mean the same thing everywhere in the repository, in components and routes alike:

- **plain** — a real place: a URL segment in routes, a surface in components
- **`_`** — a kind: a category of component, implementation-grouping
- **`()`** — pure organization: a route group in routes, an anatomical position in components

Parentheses never denote a real entity in either tree — that is the invariant that makes the grammar legible at a glance.

## Decision procedure for a new component

1. Which surface does it serve? That plain-named directory is its home — including nested surface scopes like `id/`.
2. What is it intrinsically? If the answer is a component type (`card`, `button`, `input`), it files under that underscored kind — creating the kind directory with its first real file.
3. Is it a piece of some parent component's anatomy — a header, footer, toolbar slot that only exists relative to that parent? Then it files under a parenthesized position directory _inside that parent's directory_, as `(footer)/` lives inside `_sidebar/`.
4. When both readings seem possible, apply the kind test: could it exist somewhere else and still be itself? Yes means kind; no means position.
5. Never create directories for symmetry or speculation — a tier directory exists only when a real file needs it.

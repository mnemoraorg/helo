---
description: "Helo Plane authority and object-usage rules. Apply when deciding whether Plane, repository documentation, GitHub, or code owns product information, or when using Plane modules, cycles, pages, and comments."
trigger: model_decision
---

# Plane authority and object usage

These instructions apply when creating, shaping, auditing, or implementing work tracked in the Helo Plane project (`HLO` in the Mnemora workspace). Follow the repository-wide delivery rules in `.devin/rules/workflow/`.

## Authority model

Helo uses a Plane-first product-decision system.

- Plane is the canonical system for live product decisions, decision proposals, shaping, prioritization, module scope, work-item state, ownership, and progress.
- `.docs/project/` is the canonical repo-local home for long-form business context, product scope, user stories, acceptance criteria, and implementation reference.
- Plane work items should contain concise actionable context and cite the relevant `.docs/project/` sections; do not copy long-form business context into Plane pages.
- If Plane and `.docs/project/` conflict, stop and surface the conflict instead of guessing.
- When a product decision changes in Plane, synchronize the affected `.docs/project/` documentation in the same working session when practical, or explicitly report that the documentation is stale.
- GitHub issues track implementation after work is approved for build. Do not create implementation build issues before that approval point.
- Neither Plane nor `.docs` implies that behavior is implemented. Code and verified behavior are the evidence of implementation.

Do not maintain product decisions independently in both Plane and Markdown. Edit the decision in Plane first, then synchronize the repo snapshot.

## Modules

Modules are finish-line scope boxes, not miscellaneous buckets, sprint containers, or team assignments. Helo has no modules yet — create the initial set deliberately as product slices accumulate, with approval, rather than inventing them for symmetry.

A module description should state what belongs inside and what complete means. Split a module when it accumulates too much open work or when a narrower finish line becomes clear. Do not delete completed modules; archive them when appropriate.

## Work items

Work items are either:

1. small, independently verifiable product slices; or
2. explicit product or architecture decisions that unblock product slices.

Keep implementation-only tasks such as migrations, endpoints, components, test files, and refactors in GitHub build issues unless they represent a separately verifiable product or policy requirement.

A good Plane item is small enough for one focused build slice but large enough to be demoable, testable, or decisively answered. If a title needs "and" to describe separate outcomes, split it.

## Cycles

Do not create empty cycles. Create a cycle only when a real time-boxed build is approved and items are selected for it. A cycle represents when work is being built; it is not another tagging system.

## Pages and comments

Plane pages are not the default home for Helo business context, product specifications, or decision indexes. Keep long-form business context in `.docs/project/` and keep final approved decisions visible in the decision work item itself. Use comments for discussion that should remain attached to a work item. Create a Plane page only when the user explicitly asks for a temporary working artifact outside the normal documentation boundary.

---
description: "Helo Plane audit, state-hygiene, and credential-safety rules. Apply when auditing, repairing, or reconciling Plane project state."
trigger: model_decision
---

# Plane audit and state hygiene rules

## Self-healing audit

Before creating or updating Plane work, inspect the actual Plane state. Do not assume modules, labels, states, or existing work items match this document.

Classify drift before repairing it.

Safe mechanical drift may be repaired and reported:

- missing module descriptions
- missing label descriptions
- incorrect label family grouping
- missing required pitch sections
- missing source traceability when the source is unambiguous
- obvious formatting or metadata omissions

Semantic drift must be surfaced rather than repaired:

- product behavior conflicts
- unresolved product decisions
- changed acceptance criteria
- ambiguous module ownership
- duplicate or overlapping work items
- contradictory decisions
- stale `.docs` snapshots whose correct content is unclear

Never delete, rename, merge, close, move, or rewrite existing Plane items automatically without explicit user approval. Never rewrite these instructions or the repo documentation snapshot to match accidental drift.

## State hygiene

- Keep unshaped captured work in Backlog.
- Move shaped, ready-to-build work to Todo.
- Move work to In progress only when it is actually started.
- Move states the same day reality changes.
- Blocked work keeps its state, but must receive a comment naming the blocker and linking the blocking item when possible.
- Done items should retain their completed done-when evidence rather than having criteria deleted.

## Security and credentials

Never commit Plane API tokens, webhook secrets, `.env` files, or credentials to the repository. Plane MCP access is the preferred local interaction path when available.

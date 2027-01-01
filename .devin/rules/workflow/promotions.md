---
description: "Helo branch promotion and release workflow. Apply when promoting development to staging, staging to main, validating a release candidate, or preparing a release."
trigger: model_decision
---

# Promotion rules

Promotions are deliberate; do not promote automatically after feature work.

1. **Development to staging** — only when staging validation is requested and `development` is verified. For local delivery, fast-forward `staging` from `development`; for remote delivery, use a PR. Run the relevant validation on `staging` and report the result.
2. **Staging to main** — only when a release is requested and staging has passed validation. For local delivery, fast-forward `main` from `staging`; for remote delivery, use a PR.
3. Do not push promoted branches unless remote delivery was explicitly requested. Leave the working tree on `development` after a local promotion.

If a promotion cannot fast-forward, stop and report the divergence; do not reset or rewrite branch history to force it.

## Merge-shape law

Promotions between long-lived branches (`development` → `staging`, `staging` → `main`) must use **merge commits**, never squash. Squash copies changes onto unrelated commits, destroying shared ancestry; on the next promotion, git sees both branches as independently editing the same lines and manufactures conflicts — and because rename detection cannot work across unrelated histories, renamed files silently duplicate at both paths. Feature branches into `development` may squash because they are disposable: their commits never need to flow anywhere else, only `development`'s do.

## Resolving a diverged promotion

When squash damage (or any divergence) already exists, resolve it without rewriting anything:

1. Branch off the _target_ branch (e.g. `promote/staging-resolution` off `origin/staging`) — never merge the target into the source, which would contaminate it with duplicate squash commits.
2. Merge the source branch in. Content resolution always favors the source: nothing reaches a promotion target except promotions, so the source is the source of truth by construction.
3. **Verify tree-identity, not just conflict-freedom**: `git diff origin/<source> --stat` must be empty after resolution. Unrelated histories produce no conflict for renamed files — they duplicate silently at both paths — so a clean-looking merge can still be wrong. Delete the strays at the old paths.
4. PR the resolution branch into the target and merge with a merge commit. This re-establishes shared ancestry; subsequent promotions merge cleanly.

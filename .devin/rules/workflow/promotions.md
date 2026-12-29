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

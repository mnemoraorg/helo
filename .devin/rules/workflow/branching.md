---
description: "Helo branch, commit, and local integration workflow. Apply when creating branches, committing, merging, or integrating retained work locally."
trigger: model_decision
---

# Branching and local delivery rules

## Branch model

- `development` is the integration branch. Start feature work from it; do not work directly on it.
- `staging` is the pre-release validation branch. Promote to it from `development` when staging validation is requested.
- `main` is the stable release branch. Promote to it from validated `staging` only when a release is requested.
- Use one intent-specific local branch per change, such as `feat/<name>`, `fix/<name>`, or `chore/<name>`.
- Keep work local by default. Do not push, open pull requests, or publish a release unless the user explicitly requests remote delivery.
- If `development` is absent in a fresh clone because the branch model has not been published yet, use `main` as the temporary local integration base until `development` is deliberately initialized.

## Commit message convention

Use `<type>(<scope>): <imperative summary>`, for example `feat(api): draft support responses`. Omit an unnecessary scope. Use a concise subject, followed by a blank line and `-` bullets describing what changed and why. Allowed types: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, and `revert`. For breaking changes, append `!` and include a `BREAKING CHANGE:` footer. Pull-request titles use the same Conventional Commit format. Preserve individual commits with a merge commit rather than squashing them.

Merge commits are commits too:

- Never accept generated subjects such as `Merge pull request #...`.
- Give every integration, promotion, or PR merge commit an explicit Conventional Commit subject that summarizes the delivered intent.
- Use the merge body to summarize meaningful included changes and validation when useful.

## Local loop

Run this loop for retained work:

1. **Inspect** — check the branch and working tree. Preserve unrelated changes; never reset, discard, overwrite, or stage them. If they prevent safe work, stop and report it.
2. **Branch** — start from the current integration branch and create one intent-specific branch. If a matching remote integration branch exists, fast-forward from it first; do not try to pull a remote branch that does not exist.
3. **Implement** — read applicable instructions, make the smallest complete change, and run the narrowest relevant checks. Use the package manager and scripts declared by the relevant workspace. Before changing Turborepo configuration or commands, follow the Turborepo-specific guidance in `AGENTS.md` and the installed package's documentation.
4. **Commit** — commit only the intended files on the feature branch using the convention above. Keep secrets, `.env` files, credentials, build output, generated output, dependency directories, and local state out of commits.
5. **Integrate** — fast-forward merge the feature branch into the local integration branch, delete the local feature branch, and verify the result. Do not push as part of local delivery.
6. **Report** — state the checks run, local commit, and final `git status`. Make clear that local-only commits are not backed up remotely.

Preserve unrelated working-tree changes throughout.

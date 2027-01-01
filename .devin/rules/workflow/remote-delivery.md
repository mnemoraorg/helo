---
description: "Helo remote delivery workflow. Apply when pushing branches, opening or merging pull requests, waiting for CI, or synchronizing remote branches."
trigger: model_decision
---

# Remote delivery rules

Use this loop only when remote delivery is explicitly requested:

1. Sync the integration branch with its remote using fast-forward-only updates, then create an intent-specific feature branch.
2. Implement and verify the requested change; commit only intended files.
3. Push the feature branch and open a PR targeting the integration branch. Never push directly to `development`, `staging`, or `main`.
4. Wait for required CI and any repository-required approvals; do not merge with failing checks. In a solo-maintainer repository with no independent reviewer, the PR author may merge after required checks pass if repository rules allow it. GitHub does not accept self-approval.
5. Merge only after required checks pass and any required approvals are satisfied. The merge shape depends on the branch lifetimes — see the merge-shape law in `promotions.md`: promotions between long-lived branches always use merge commits, while disposable feature branches into `development` may squash.
   - For merge commits, always provide the subject and body explicitly, for example with `gh pr merge --merge --subject "<type>(<scope>): <summary>" --body "<summary>"`.
   - Never use GitHub's generated `Merge pull request #...` subject.
6. Delete the remote and local feature branch, fetch/prune, and fast-forward local branches where possible. Leave the working tree on the integration branch.

If a required CI check, merge, or sync is blocked, report it instead of treating delivery as complete. Local-only commits are not backed up remotely.

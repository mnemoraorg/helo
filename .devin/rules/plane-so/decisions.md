---
description: "Helo Plane decision and scope rules. Apply when shaping, approving, rejecting, or implementing product or architecture decisions, open questions, or scope boundaries."
trigger: model_decision
---

# Plane decision and scope rules

## Decision work items

Use a `Work / Decision` label for product and architecture decision items. If that label does not exist yet, create it during the approved Plane setup rather than substituting a parallel naming system.

Decision states mean:

| State       | Meaning for a decision item                 |
| ----------- | ------------------------------------------- |
| Backlog     | Question captured but not ready to evaluate |
| Todo        | Ready to shape or evaluate                  |
| In progress | Being analyzed or shaped                    |
| In review   | Proposal awaits approval                    |
| Done        | Decision approved and recorded              |
| Cancelled   | Rejected, superseded, or no longer relevant |

A decision is not complete merely because discussion happened. Before moving it to Done, record the approved answer in the decision item itself, including any constraints and affected user stories.

Keep decision items in the module they affect. Use the decision label to filter decisions across modules rather than creating one catch-all decision module.

## Open product decisions

Never silently resolve open product decisions during implementation. Represent them as explicit decision work items, or list them as blocking rabbit holes in affected product slices.

This applies especially to:

- the autonomy spectrum — copilot drafting versus auto-answering, confidence thresholds, and which categories may never auto-send (refunds, angry customers)
- knowledge-base ownership — what sources feed answers, how founders author and correct them, how wrong answers get retracted
- workspace and multi-agent modeling — deferred until a second human exists; do not introduce silently
- additional channels beyond email — chat, SMS, forms are deliberately unapproved
- attachment serving — public links are forbidden; signed URLs or authenticated endpoints need a decision when a consumer exists

## Scope guard

Do not create or implement items for unapproved behavior unless the product decision is approved in Plane and the repo snapshot is synchronized. Currently unapproved examples include multi-agent workspaces, additional channels, Pub/Sub push sync, vector/embedding pipelines before the knowledge-base slice exists, and team-oriented features that contradict the solo-founder wedge.

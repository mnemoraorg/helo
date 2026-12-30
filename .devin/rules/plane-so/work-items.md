---
description: "Helo Plane work-item writing rules. Apply when creating or updating Plane titles, descriptions, labels, assignment, priority, or product-slice granularity."
trigger: model_decision
---

# Plane work-item writing rules

## Required work-item content

Write Plane descriptions through `description_html`. Do not paste raw Markdown; Plane stores rich text/HTML. However, structure the HTML so it scans like a concise Markdown document: short headings, short paragraphs, and bullets instead of dense prose.

For product slices:

```html
<h3>Problem</h3>
<p>What user or business problem this solves.</p>
<h3>Appetite</h3>
<p>How much time this is worth, or unshaped.</p>
<h3>Solution sketch</h3>
<p>Rough approach and affected area.</p>
<h3>Rabbit holes</h3>
<ul>
  <li>Unresolved decision or risky detail.</li>
</ul>
<h3>No-gos</h3>
<ul>
  <li>Behavior explicitly outside scope.</li>
</ul>
<h3>Done when</h3>
<ul>
  <li>Concrete, checkable outcome.</li>
</ul>
<h3>References</h3>
<p>Relevant `.docs/project/` section; related HLO-x items.</p>
```

For decisions:

```html
<h3>Decision needed</h3>
<p>What decision is needed and why it blocks work.</p>
<h3>Current direction</h3>
<p>Selected direction or current recommendation, if any.</p>
<h3>Open questions</h3>
<ul>
  <li>Unresolved detail that still needs approval.</li>
</ul>
<h3>Boundaries</h3>
<ul>
  <li>Constraint or ownership boundary that must not be crossed.</li>
</ul>
<h3>Done when</h3>
<ul>
  <li>Approved decision and constraints are recorded in this item.</li>
  <li>Affected work items and `.docs/project/` documentation are identified.</li>
</ul>
<h3>References</h3>
<p>Relevant `.docs/project/` section; related HLO-x items.</p>
```

When approving a decision, update `Current direction` into the approved decision and include the date and approver when relevant. Keep long-form rationale or business context in `.docs/project/`; keep only concise actionable context in the Plane item.

## Titles, labels, and assignment

- Use `Verb + deliverable` titles, preferably under 60 characters.
- Do not prefix titles with user-story IDs; cite the source in the description instead.
- Use the existing Helo families `Work / ...` (Feature, Fix, Decision, Documentation, Maintenance) and `Area / ...` (Agent, Customer, Platform); do not create parallel labels for the same meaning.
- Use exactly one `Work / ...` label and exactly one `Area / ...` label on each work item.
- Assign work to Francis Ignacio unless another owner is explicitly chosen.
- Use priority only for genuine urgency or blocking work, not as a second status system.

## Granularity boundary

Plane items should answer "what product slice or decision must exist?" GitHub issues answer "how will we implement it?"

Examples that belong in Plane:

- Build conversation inbox reading surface
- Decide AI autonomy spectrum and confidence thresholds
- Build reply composition and sending
- Build knowledge-base authoring and indexing

Examples that usually belong in GitHub build issues after approval:

- Add conversations database migration
- Create inbox API endpoint
- Add inbox page component
- Add sync idempotency regression test

A Plane item may mention expected implementation areas, but should not become a checklist of every file or technical step.

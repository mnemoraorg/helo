---
description: "Helo documentation-to-Plane synchronization rules. Apply when moving product documentation into Plane or synchronizing Plane decisions back into repository documentation."
trigger: model_decision
---

# Plane synchronization rules

Helo started Plane-first, so there is no migration backlog — but the transformation discipline applies whenever content moves between `.docs/project/` and Plane in either direction.

Do not copy `.docs` wholesale into Plane. Transform each documentation element according to its purpose:

| `.docs` content                                | Plane representation                                                 | Synchronization rule                                                                                                                          |
| ---------------------------------------------- | -------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| Product direction, users, and scope boundaries | `.docs/project/` plus concise module descriptions                    | Keep long-form context in the repo docs and cite the relevant section from Plane items.                                                      |
| Product areas                                  | Modules                                                              | Create modules deliberately as slices accumulate, with approval.                                                                              |
| User stories                                   | One or more product-slice work items                                 | Use `Verb + deliverable` titles; cite the source story in the description rather than the title.                                             |
| Acceptance criteria                            | `Done when` bullets inside work items                                | Do not create separate work items for criteria unless one is independently deliverable.                                                      |
| Open product decisions                         | Decision work items with `Work / Decision`                           | Record the approved answer in the decision item before marking Done.                                                                         |
| Core journeys                                  | `.docs/project/` or integration-level `Done when` criteria           | Use journeys to validate that slices connect end to end.                                                                                     |
| Out-of-scope behavior                          | Scope guard in `.docs/project/`, module descriptions, or item no-gos | Do not create implementation items unless the scope decision changes first.                                                                  |
| Technical implementation steps                 | GitHub build issues after approval                                   | Keep migrations, endpoints, components, tests, and file-level tasks out of Plane unless they are separately verifiable product requirements. |

Synchronization should preserve meaning rather than rewrite scope. When the correct Plane representation is ambiguous, stop and ask instead of guessing.

When a product decision changes in Plane, update affected `.docs/project/` documentation in the same working session when practical, or explicitly report that the documentation is stale. When the vision or scope boundaries change in conversation, capture them in the decision work item first — never let chat history become the only record of a product decision.

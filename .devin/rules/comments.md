---
description: "Helo comment discipline: code carries no comments by default in any language. Apply when writing or editing code anywhere in the repository."
trigger: model_decision
---

# Comment discipline rules

Do not write comments in code. Not doc comments, not inline comments, not section banners — in any language, in any app, tests included. Names, types, structure, and small functions carry the explanation; a comment means the code underneath it has failed to be clear, and the correct response is almost always to clarify the code rather than to annotate it.

**Where the knowledge goes instead.** Rationale, invariants, and design decisions live in commit messages, PR bodies, `.devin/rules/`, and `.docs/` — places that are versioned, searchable, and impossible to drift out of sync with a specific line. A comment is the worst home for knowledge: invisible from outside the file, unverifiable, and the first thing to rot when the code moves.

**The rare exception.** A comment earns its place only when all of these hold: the behavior is genuinely surprising, the surprise cannot be removed by renaming or restructuring, and the cost of a future reader not knowing it is high — for example a workaround for a specific upstream bug, or a non-obvious constraint imposed by an external system. It explains _why_ in one or two lines, never _what_ — the code already says what. When in doubt, do not write it.

**Enforcement direction.** Never add comments to new or edited code. Remove comments that violate this rule only in code you are already changing for another reason, or in comments you introduced yourself — do not sweep the repository deleting pre-existing comments as a side effect of unrelated work.

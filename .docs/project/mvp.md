# MVP feature scope

**Status:** Repo-local home for agreed first-release product and business context. Plane project `HLO` is the canonical system for live product decisions and shaping; update Plane first, then synchronize this document. This document describes intended product behavior; it does not claim these features are implemented.

## Product direction

Helo is an open-source, self-hostable, AI-native helpdesk for solo technical founders. It connects to a support inbox, learns the founder's own product knowledge, and answers customer support email — drafting for approval at first and earning widening autonomy as the founder gains trust. The wedge is narrow on purpose: one person, one inbox, answers grounded in their own knowledge, running on their own hardware or cheap hosting, with customer data never leaving infrastructure they control.

Helo is not a Zendesk clone. It deliberately omits team coordination because its first users are teams of one. The category is helpdesk; the deployment model is self-hosted in the spirit of Chatwoot and Zammad; the difference is that AI answering is the center of the product rather than a bolt-on.

## Users

- **The founder-operator** — a solo technical founder drowning in repetitive support mail. They connect the inbox, feed the knowledge base, approve or correct answers, and progressively delegate. This is the user every slice serves first.
- **The customer** — the founder's end user writing to the support inbox. They never see helo; they only experience faster, accurate answers.

## In scope

### Inbox connection and ingestion

- Connect a Gmail support inbox through OAuth with permission to read, reply, and label.
- Continuous polling sync of conversations into helo's own operational store: threads, messages with full plain-text bodies, attachments in object storage.
- Initial backfill bounded to recently active conversations; older threads materialize lazily when they reactivate. Gmail remains the store of record for deep history.
- **Implemented and verified — HLO-1.**

### Conversation reading surface

- The founder can see the synced inbox inside helo: conversations, their participants, bodies, and attachments.
- This is the first visible product surface and the prerequisite for everything downstream.

### Replying

- The founder can reply to a conversation from inside helo; replies send through the connected Gmail account and thread correctly in the customer's mail client.

### Knowledge base

- The founder authors or imports product knowledge — FAQs, policies, how-things-work answers.
- Knowledge is indexed for semantic retrieval so answers can be grounded in what the founder actually wrote rather than model improvisation.
- Wrong answers can be corrected at the source; corrections take effect in future answers.

### AI answering with progressive trust

- Incoming support mail is answered by retrieval-grounded drafting: the AI assembles relevant knowledge and conversation context, then composes a reply.
- The autonomy spectrum is progressive trust: drafts require approval at first; categories of questions graduate to automatic sending as the founder watches the system answer correctly.
- High-stakes categories — refunds, angry customers, anything uncertain — always surface to a human regardless of trust level.
- The exact autonomy mechanism, confidence thresholds, and graduation rules are an open product decision tracked in Plane, not an implementation detail.

## Out of scope

- Multi-agent workspaces, teams, assignment, roles — irrelevant until a second human exists.
- Additional channels — chat, SMS, social, contact forms. Email is the first transport; the architecture leaves room but nothing is approved.
- Pub/Sub push sync, webhook infrastructure — polling is deliberate; self-hosters must not need a Google Cloud Pub/Sub project.
- Vector/embedding pipelines before the knowledge-base slice exists.
- SLAs, analytics, customer-facing portals, automation rules, satisfaction surveys.
- Native mobile apps.

## Core journey

The validating end-to-end journey for the MVP: a founder connects their support inbox, authors a handful of knowledge entries, and a real customer email arrives. Helo drafts a correct, grounded answer the founder approves with minimal editing. After repeated correct drafts, the founder trusts the system to answer that category automatically — and support stops being a daily time cost. Slices should be checked against this journey: anything not serving it is suspect.

## Open product decisions

Tracked as decision work items in Plane with `Work / Decision`; never resolve them silently in implementation:

- AI autonomy spectrum — confidence thresholds, graduation rules, categories that never auto-send
- Knowledge-base ownership — authoring model, correction and retraction flow
- Attachment serving — signed URLs versus authenticated endpoints, when a consumer exists

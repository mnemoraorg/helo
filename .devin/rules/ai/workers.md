---
description: "Helo AI service worker rules. Apply when changing background jobs, automation workers, scheduling, queues, or asynchronous support-processing behavior."
trigger: model_decision
---

# AI service worker rules

- `workers/` owns background automation jobs and worker entrypoints.
- Workers should compose configuration, infrastructure, and feature services; keep entrypoints small.
- Reuse business workflows from `modules/` instead of duplicating support automation logic in workers.
- Workers should not depend on FastAPI request or response objects.
- No queue, scheduler, or background execution system has been chosen yet. Inspect requirements before introducing one.
- Make worker behavior observable and safe to retry once real automation exists.
- Treat inbound customer messages, drafts, and automation decisions as sensitive operational data.

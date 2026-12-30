---
description: "Helo AI service persistence rules. Apply when changing database configuration, migrations, ORM models, repositories, sessions, or persistence boundaries."
trigger: model_decision
---

# AI service persistence rules

- `db/` owns database connection/session setup, shared database base objects, migration configuration, and migrations.
- `psycopg[binary]` is installed as the PostgreSQL driver. No ORM or migration framework has been chosen yet; inspect product requirements and current dependencies before introducing one.
- Feature-owned domain/data models, including ORM models when needed, live in `modules/<feature>/models.py`, not in a centralized `db/models.py`.
- `modules/<feature>/repository.py` owns persistence queries for that feature.
- `modules/<feature>/service.py` owns business workflows and coordinates repository operations.
- Keep business rules out of migration files, database session setup, and shared persistence infrastructure.
- Keep multi-write transactions at the service/use-case boundary when persistence is introduced.
- Do not commit local database files, credentials, `.env` files, dumps, or customer data.

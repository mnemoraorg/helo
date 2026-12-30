# Devin agent configuration in helo

This document explains how this repository exposes instructions, rules, skills, and reference material to Devin.

## Mental model

Devin uses different kinds of markdown for different jobs:

| Location                        | Purpose                                                | When it is used                                                                         |
| ------------------------------- | ------------------------------------------------------ | --------------------------------------------------------------------------------------- |
| `AGENTS.md`                     | Short, cross-tool, always-on project rules and routing | Loaded automatically at session start                                                   |
| `AGENTS.local.md`               | Personal local rules that should not be committed      | Loaded automatically when present; keep gitignored                                      |
| `.devin/rules/**/*.md`          | Devin-native modular rules, one concern per file       | Discovered recursively and activated according to each file's frontmatter               |
| `.devin/global_rules.md`        | One Devin-native always-on rules file                  | Loaded automatically when present                                                       |
| `.devin/skills/<name>/SKILL.md` | Reusable workflows or methods Devin can invoke         | Used when invoked explicitly or selected because the task matches the skill description |
| `.docs/`                        | Long-lived human and agent reference material          | Read only when linked, requested, or needed                                             |

The important distinction is:

- **Rules** tell Devin how to behave while working in this repository.
- **Skills** teach Devin how to perform a reusable task or workflow.
- **Reference docs** store facts, decisions, architecture, and explanations.
- **ICM workspaces** are operational knowledge/process structures, not automatically Devin configuration.

## Why this repository uses `.devin/`

Devin does not treat arbitrary `.agents/*.md` files as automatic project instructions. Devin can discover cross-agent skills at `.agents/skills/<name>/SKILL.md`, but this repository standardizes on `.devin/` for Devin-native configuration.

The preferred layout is:

```text
helo/
├── AGENTS.md
├── .devin/
│   ├── rules/
│   │   ├── principles/
│   │   │   └── soc.md
│   │   ├── workflow/
│   │   │   ├── baseline.md
│   │   │   ├── branching.md
│   │   │   ├── local-services.md
│   │   │   ├── promotions.md
│   │   │   └── remote-delivery.md
│   │   ├── auth/
│   │   │   └── structure.md
│   │   ├── api/
│   │   │   ├── structure.md
│   │   │   ├── persistence.md
│   │   │   ├── auth-integration.md
│   │   │   ├── postman.md
│   │   │   └── testing.md
│   │   ├── ai/
│   │   │   ├── structure.md
│   │   │   ├── fastapi.md
│   │   │   ├── data.md
│   │   │   ├── integrations.md
│   │   │   ├── testing.md
│   │   │   └── workers.md
│   │   ├── database.md
│   │   ├── turborepo.md
│   │   └── web.md
│   └── skills/
│       └── icm-architect/
└── .docs/
    └── devin.md
```

## Root `AGENTS.md`

The root `AGENTS.md` is the always-on entrypoint. Keep it concise:

- product identity
- repository map
- non-negotiable engineering rules
- package-manager and verification guidance
- links to deeper rules and reference material

Do not use it as a dumping ground for long architecture documents. Link to deeper material instead.

The Turborepo-managed block in `AGENTS.md` is generated and may be re-added by Turbo. Preserve that block and edit project-specific content outside it.

## Modular rules in `.devin/rules/`

Use one file per concern. Devin discovers rules recursively, so larger areas can be split into subdirectories:

```text
.devin/rules/
├── principles/
│   └── soc.md            # model-decided Separation of Concerns architecture rules
├── workflow/
│   ├── baseline.md        # small always-on implementation and verification rules
│   ├── branching.md       # model-decided branch/commit/local integration rules
│   ├── remote-delivery.md # model-decided push/PR/CI rules
│   ├── promotions.md      # model-decided staging/release promotion rules
│   └── local-services.md  # model-decided local service lifecycle rules
├── api/
│   ├── structure.md       # glob-activated Rust API ownership and safety rules
│   ├── persistence.md     # model-decided Diesel persistence rules
│   ├── auth-integration.md # model-decided auth-service integration rules
│   ├── postman.md         # model-decided Postman contract rules
│   └── testing.md         # model-decided Rust testing rules
├── ai/
│   ├── structure.md       # glob-activated AI service ownership and safety rules
│   ├── fastapi.md         # model-decided FastAPI/HTTP rules
│   ├── data.md            # model-decided persistence rules
│   ├── integrations.md    # model-decided external provider rules
│   ├── testing.md         # model-decided testing rules
│   └── workers.md         # model-decided worker rules
├── database.md            # model-decided cross-service database rules
├── turborepo.md           # Bun/Turbo workspace behavior
└── web.md                 # apps/web rules, when the web app exists
```

Nesting alone does not reduce token usage. If every nested rule uses the same broad glob, they can still activate together. Token efficiency comes from activation design:

- Keep small baseline rules `always_on` or broadly globbed.
- Use `model_decision` for specialized instructions that are only sometimes relevant.
- Use narrower globs for rules truly scoped to one subtree.
- Do not duplicate the same instruction in multiple rule files.
- Do not place loose notes in `.devin/rules/`; every markdown file there is treated as a rule.

Rules support frontmatter controlling activation:

```markdown
---
description: "Helo API rules"
trigger: glob
globs: "apps/api/**"
---

# Helo API rules

...
```

Supported trigger values are:

- `always_on` — active in every session
- `manual` — only used when explicitly invoked
- `model_decision` — Devin decides when the rule is relevant from its description
- `agent` — agent-oriented activation
- `glob` — activated when working with matching files

Use `always_on` sparingly. Prefer `glob` or `model_decision` for detailed rules so unrelated tasks do not consume context.

## Skills in `.devin/skills/`

Skills are reusable procedures. They are not permanent project rules.

This repository currently vendors:

```text
.devin/skills/icm-architect/
```

`icm-architect` is a methodology skill for designing or restructuring folder-and-markdown workspaces where the structure itself guides an agent. It can be useful for support workflows, knowledge pipelines, review processes, and operational playbooks.

It does not run merely because it exists. Use it explicitly with requests such as:

- `/icm-architect`
- "ICM this support workflow"
- "Build me a workspace for helo's support knowledge"
- "Structure this for agents"

## Reference material in `.docs/`

Use `.docs/` for stable explanatory material that is useful to people and agents but should not always be injected into context:

- product vision and scope
- architecture decision records
- support-domain concepts
- operational documentation
- explanations of repository tooling, including this file

Rules may link to `.docs/` files when deeper reading is necessary.

## Personal rules

Use `AGENTS.local.md` for personal preferences that should not be shared with collaborators. Add it to `.gitignore`:

```gitignore
AGENTS.local.md
```

Do not put personal secrets, credentials, or machine-local configuration in committed rules.

## Maintenance rules

1. Keep `AGENTS.md` short and current.
2. Keep `.devin/rules/` files focused on behavior, not long narrative documentation.
3. Store long-lived explanations in `.docs/` and link to them.
4. Do not duplicate facts across files; choose one home and link elsewhere.
5. Update rules when repository structure or package scripts change.
6. Do not create speculative rules for architecture that does not exist yet unless they are explicitly scoped as forward-looking.
7. Never commit secrets, `.env` files, credentials, generated output, or local machine state.

# Wayfinder Documentation Roadmap

Create and review the 15 project documents below first. Then, when requested, create a Spec Kit package for each feature using those documents as its sources. The feature packages use the agreed project rules, contracts, and acceptance expectations.

| # | Document | Coverage | State |
| --- | --- | --- | --- |
| 01 | [PRD](../product/Wayfinder_PRD_v1.0.md) | Problem, objectives, users and journeys, requirements, scope and exclusions, acceptance criteria and success measures. | Product requirements recorded. |
| 02 | [Design](../design/design.md) | UI and UX rules for color, typography, spacing, layout, reusable components, responsive behavior, loading, error and empty states, accessibility, and interactions. | Page behavior recorded. Visual system details are open. |
| 03 | [Architecture](../architecture/ARCHITECTURE.md) | Frontend, backend and storage technologies, project structure, component ownership, communication, data flow, and scalability decisions. | All ten parts recorded. Iron Web 1.0 baseline selected. Runtime qualification pending. |
| 04 | [Database](../architecture/database.md) | Entity relationships, tables and types, keys, constraints, indexes, transactions, migrations, backups, and recovery. | In progress. Logical automation schema and lifecycle ready for review. |
| 05 | API | Typed desktop commands and events, worker message contracts, inputs, outputs, validation, errors, and access checks. Define pagination and request limits where applicable. Describe HTTP contracts for surfaces that actually use HTTP. | Planned |
| 06 | Agents | Coding-agent instructions in `AGENTS.md`, covering conventions, sources to consult, security rules, tests, and when to ask for human approval. | Planned |
| 07 | README | Human entry point for the rebuild, supported features, quick start, development commands, and documentation links. | Rebuild README planned. [Iron Web 1.0 README](../../Iron%20Web%201.0/README.md) covers the memory engine. |
| 08 | Plan | Development phases, milestones, dependencies, implementation order, completion criteria, and verification checkpoints. | Planned |
| 09 | Setup | Required software and versions, install commands, environment templates, database setup, and development and production configuration. | Planned |
| 10 | Features | User stories, business rules, edge cases, required permissions, and acceptance coverage for each feature. | Planned |
| 11 | Auth | Windows user identity, workspace and task access, scoped grants and approvals, connection and browser identity, expiry, and recovery. Add registration or remote session contracts only if the product scope calls for them. | Planned |
| 12 | MCP | Supported servers and tool contracts, permitted resources, file, database and browser access boundaries, and failure behavior. | Planned |
| 13 | Integrations | Enabled external service contracts, including model providers, storage and notifications where applicable, plus timeouts, retries, secrets, and fallback behavior. | Planned |
| 14 | Testing | Unit, integration, end-to-end, security, load and concurrency, regression, and CI quality gates. | Planned |
| 15 | Debugging | Steps for reproducing issues, inspecting logs and traces, identifying causes, fixing them, and verifying the result with regression tests. | Planned |

## Feature spec phase

Use numbered feature slugs. The authentication name below illustrates the folder structure. Feature selection and ordering come from the agreed product scope and development plan.

~~~text
specs/
├── 001-authentication/
│   ├── spec.md
│   ├── plan.md
│   ├── research.md
│   ├── data-model.md
│   ├── quickstart.md
│   ├── docs/engineering/TASKS.md
│   ├── contracts/
│   └── checklists/
└── 002-next-feature/
~~~

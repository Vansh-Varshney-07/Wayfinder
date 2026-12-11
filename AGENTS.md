# Wayfinder agent instructions

Work from the Wayfinder repository root. Read applicable scoped instructions, check the working tree, and preserve existing changes.

## Source of truth

- [PRD](docs/product/Wayfinder_PRD_v1.0.md) defines product scope, user journeys, and acceptance criteria.
- [Design](docs/design/design.md#design-context-for-implementation) defines interaction, UI behavior, and approved design decisions.
- [Architecture](docs/architecture/ARCHITECTURE.md) defines system boundaries, ownership, and integration. Consult the [database design](docs/architecture/database.md) for storage changes.

Read the sections relevant to the task before editing. Follow approved decisions and surface material conflicts before changing behavior.

## Implementation and verification

- Follow the [development methodology](docs/engineering/DEVELOPMENT-METHODOLOGY.md) and [decision authority](docs/engineering/AI-AND-FOUNDER-DECISIONS.md). Verify the affected entry points and report any gaps.
- For UI work, follow the [desktop guidelines](docs/design/UI-UX-GUIDELINES.md) and update them with the observed verification. Use the [component inventory](docs/design/COMPONENT-INVENTORY.md) and [skill registry](docs/engineering/SKILL-REGISTRY.md) to find existing patterns.
- Run [Automatic Change-Impact Analysis](.agents/skills/automatic-change-impact-analysis/SKILL.md) only when explicitly requested.

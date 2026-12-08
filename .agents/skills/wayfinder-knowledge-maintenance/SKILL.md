---
name: wayfinder-knowledge-maintenance
description: >-
  Use for a newly discovered or explicitly remembered Wayfinder requirement, stale technical evidence, or a decision-driven documentation update.
---

# Requirements discovery, research verification, knowledge maintenance and documentation sync

For durable UI/UX knowledge, look for existing UIUX, desktop, accessibility, Human–AI and feature obligations before adding a record. Use the [UI/UX records](../../../docs/engineering-knowledge/requirements/ui-ux.json), evidence and exceptions in the [knowledge system](../../../docs/engineering-knowledge/README.md#uiux-lookup). Keep evidence, proposals, approved decisions and implementation state separate. Record the affected surface/state and a future trigger, then verify retrieval and source joins.

## Inputs and authority

Read the catalogue index and [decision authority](../../../docs/engineering/AI-AND-FOUNDER-DECISIONS.md). Read the affected source owner through the [documentation audit](../../../docs/engineering/DOCUMENTATION-AUDIT.md). Accept an explicit request to remember a requirement as authorization to record it. Its product approval still depends on the exact instruction and its decision owner.

## Discover, verify and persist

1. Identify trigger, boundary, supported versions, observable result and failure case. Search the catalogue and product decision IDs first. Update an existing entry when the core behavior is equivalent. Preserve prior decisions and IDs.
2. Look up primary evidence through [research](../../../docs/research/README.md) if versions are uncertain, a source is stale, or code/spec disagree. Record title, version/date, locator, applicability, limitation and what actually ran. Use current code for implementation status.
3. Add or amend the affected JSON entry in [engineering knowledge](../../../docs/engineering-knowledge/README.md). Capture applicability and exclusion, related IDs, failure and acceptance, trigger, scope, priority, risk, source/finding and relevant skill and test. Mark proposed or pending-founder when authority remains open. Record supersession and time-limited exceptions in their authoritative owner.
4. Update the finding and source joins and append a dated knowledge-history row. Synchronize affected runbooks or contracts through their owners. When scoped docs conflict, report the affected decision with sources instead of normalizing wording in place.
5. Run scoped schema/reference checks. Confirm the triggering terms retrieve the updated record in a later read. Report IDs changed, evidence, authority, owner, relevant test, exclusions and open decisions.

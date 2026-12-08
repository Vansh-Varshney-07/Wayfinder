# UIUX-20 · Extend deterministic governance checks

Recorded 2026-12-06. Checkout baseline `f42effe2951f73415ff58b597390bed295f02e69`.

Extended the [existing verifier](../verify-governance.py) with UI/UX archive/hash and crosswalk verification, domain schema checks, source and skill joins, capability coverage, evidence and dependency links, consent and scenario validation, and the pinned governance-only diff check. Historical WF catalogue snapshots still exclude UI/UX additions.

Use `python -B docs/engineering/verify-governance.py` for the engineering baseline and `python -B docs/engineering/verify-governance.py --uiux --uiux-scope` for this extension and its diff. [Aggregate results](UIUX-22.md)

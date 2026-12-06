---
name: wayfinder-artifact-and-skill-security
description: >-
  Use for Wayfinder parsing, previews, saves, artifact export or product skill packaging, permissions and update safety.
---

# Artifact/file security and product skill compatibility

## Choose file or product skill mode

Read [artifact and skill requirements](../../../docs/engineering-knowledge/requirements/connections-and-artifacts.json) and [source evidence](../../../docs/research/extended/artifacts-and-product-skills.md). Identify supported formats, renderer/native permission boundary, active version and expected impact.

- **Artifacts.** Follow file import, type and size validation, content access and preview isolation. Test benign invalid, oversized or locked files. Establish version lineage, conflict handling, autosave recovery and permissioned export. Compare hashes of selected internal revision, exported bytes and original on a disposable destination. Check interruption, externally changed source, restore and error UI.
- **Product skills.** Inventory author, source, version, digest, install/update/remove, declared and actual permissions and compatibility. Agent Skills metadata can describe a package, while the product enforces its runtime authority. Verify explicit privilege changes, permissions from external content, disablement and rollback using a harmless package fixture.
- **Decision.** Identify when adopted file formats, parser dependency, sandbox or export destination/capability change. Use defensive and data reviews for their specific boundaries. Return exact file paths/classes, applicable requirements, test observations, unresolved authority and a clear scope exclusion for engineering skill packaging.

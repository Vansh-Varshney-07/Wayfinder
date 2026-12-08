# UIUX-02 · Preserve and crosswalk the handbook

Recorded 2026-12-06. Checkout baseline `f42effe2951f73415ff58b597390bed295f02e69`.

Copied the supplied handbook as bytes to [the original archive](../../research/original/ui-ux-engineering-handbook.md). PowerShell `Get-FileHash` matched the supplied and archived SHA-256 `F5C1FC34964A38311C5CCE8C656CC5983D7CFD094BACEB85B6928FE24F90C2EC`. [Git attributes](../../research/original/.gitattributes) disable text normalization for the archive.

All 37 numbered entries map to actual catalogue IDs in the [crosswalk](../../research/synthesis/ui-ux-handbook-crosswalk.md). The non-catalogue examples, draft prompts and methods have recorded dispositions. The archive's opaque citation tokens were retained, and primary citations were verified independently. [Narrow prompts](../../research/research-prompts/ui-ux-prompts.md)

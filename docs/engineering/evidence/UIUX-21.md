# UIUX-21 · Run scenario and client verification

Recorded 2026-12-06. Checkout baseline `f42effe2951f73415ff58b597390bed295f02e69`.

All 14 exercises ran against actual requirement records and registered skill paths. The table records the observed routing. Detailed checks, exact triggers and skill expectations are in [the scenario fixture](governance-scenarios.json). [Runner](governance-tabletops.py)

| Scenario | Candidate requirements | Extended analysis in the exercise | Founder hold |
| --- | ---: | --- | --- |
| Settings toggle | 4 | Declined | No |
| Dialog | 3 | Accepted | No |
| New conversation window | 4 | Accepted | Yes |
| Chat composer | 5 | Accepted | No |
| Connector | 7 | Accepted | Yes |
| Agent approval | 7 | Accepted | Yes |
| Memory controls | 6 | Accepted | Yes |
| Workflow scheduler | 7 | Accepted | Yes |
| Streaming | 5 | Accepted | No |
| Artifact preview | 5 | Accepted | No |
| Spacing fix | 3 | Declined | No |
| Complete redesign | 3 | Accepted | Yes |
| Declined analysis and clipped error | 4 | Declined | No |
| Remember a dialog-focus principle | 2 | Direct retention route | No |

Each normal scenario had one offer. The retention scenario used a disposable proposed record, then reopened it by its new trigger. The simulations assert expected routing and authority. They do not implement the feature or execute real approvals.

Codex CLI 0.166.0 `codex debug prompt-input` showed the root UI/UX instructions and exact new skill file in model-visible context. A separate ephemeral read-only client run could not open project files due to a local Windows execution failure. In a second ephemeral run, the exact skill and relevant catalogue records were provided as input. Codex identified routine authority and UIUX-005, UIUX-007, UIUX-012 and UIUX-013, selected a minimum-width render plus keyboard and focus checks, and preserved the decline. This exercised reasoning with the skill and separately verified native discovery. Tool-backed skill reading in the child run remains unverified.

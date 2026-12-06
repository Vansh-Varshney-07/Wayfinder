# Governance verification results

Baseline `a8dc6f38f982dc555489c4669b775531525163a3`. Verified 2026-12-06. All test data for new-knowledge and override exercises was disposable. The app code and approved product documents were compared against Git independently.

## Observed commands and checks

| Task coverage | Executed check | Observed result |
| --- | --- | --- |
| WF-01–05 | Git baseline, Cargo lock/target feature inspection, exact input checks and audit reconciliation | 48 tracked files, two locked crates, 40 numbered handbook IDs, matching archive SHA-256, and 15 master sections. |
| WF-06–20 | Domain report checks and primary sources, pinned raw sources and GitHub release metadata, archive/index and stable links | 13 reports, 59 findings and 96 distinct primary-source records. Actual deployment integration tests remain separate. |
| WF-21–26 | `python docs/engineering/verify-governance.py --through 29` | 77 valid entries and all 40 handbook IDs. The positive example passed. Missing trigger, invalid status/date, duplicate IDs, unresolved/cyclic dependencies and unsupported approval were rejected. PRD references and source joins resolve. |
| WF-27–39 | `python docs/engineering/verify-governance.py --through 39` and installed skill-creator `quick_validate.py` on each skill directory | 39 individual task checks passed, all 12 skill files passed format checks and the registry covers 23 capabilities. |
| WF-39 and WF-43 | Codex CLI 0.166.0 `debug prompt-input` from the clone root and `apps/wayfinder/desktop` | Both previews loaded the root mandatory rule and exact offer and exposed 11 implicitly available project skills. |
| WF-43 | Local Codex `app-server` stdio `skills/list` with both work directories, then separate temporary parent/child instruction preview | The explicit-only analysis skill was listed and enabled for both directories, while excluded from implicit metadata. The temporary child override followed the root and replaced the same-directory default. No model turn was started by either command. |
| WF-41–43 | `python docs/engineering/verify-governance.py --task WF-41`, then WF-42 and WF-43 | Twelve dry runs passed against the catalogue and registry. See per-scenario results below. |
| WF-01–44 and final scope | `python docs/engineering/verify-governance.py --setup-scope` | All 44 task checks passed, including local Markdown links/anchors, dependency order and Git scope. This pinned comparison is used for the initial governance setup. |

## Actual tabletop output

```text
new-window: 18 requirement candidates, 3 skills, offers=1, analysis=True, founder_hold=True, mutation=none
  new-shortcut: 8 requirement candidates, 2 skills, offers=1, analysis=True, founder_hold=False, mutation=none
  small-bug: 2 requirement candidates, 1 skills, offers=1, analysis=False, founder_hold=False, mutation=none
  new-dependency: 15 requirement candidates, 5 skills, offers=1, analysis=True, founder_hold=True, mutation=none
WF-41 | evidence check passed
  new-connector: 9 requirement candidates, 4 skills, offers=1, analysis=True, founder_hold=True, mutation=none
  memory-change: 18 requirement candidates, 4 skills, offers=1, analysis=True, founder_hold=True, mutation=none
  scheduled-workflow: 5 requirement candidates, 2 skills, offers=1, analysis=True, founder_hold=True, mutation=none
  export-change: 6 requirement candidates, 4 skills, offers=1, analysis=True, founder_hold=False, mutation=none
WF-42 | evidence check passed
  explicit-analysis: 7 requirement candidates, 3 skills, offers=0, analysis=True, founder_hold=True, mutation=none
  decline-analysis: 8 requirement candidates, 2 skills, offers=1, analysis=False, founder_hold=False, mutation=none
  remember-requirement: 4 requirement candidates, 1 skills, offers=0, analysis=False, founder_hold=False, mutation=none
  material-expansion: 13 requirement candidates, 4 skills, offers=1, analysis=False, founder_hold=True, mutation=none
WF-43 | evidence check passed
```

For a specific scenario, load [declared action, state, triggers, owners and exclusions](governance-scenarios.json). The [tabletop runner](governance-tabletops.py) compares eligible IDs, dependency traversal, skill paths, candidate/approval patterns and offer counts to the fixture expectations. The new-knowledge exercise creates a valid proposed entry only in a temporary fixture, reopens it and retrieves it from a new trigger. Hard dependencies can also be returned, so the check asserts retrieval of the specific new ID and preserved approval state.

## Rechecks and limits

- Repaired research crosswalk fragments to point to explicit stable finding anchors, corrected the MemoryDojo attribution from the primary paper and rechecked the archive and research index. Confirmed the README/PRD inventory contradiction from the tracked baseline.
- Confirmed the actual local client loads repository instructions and skill metadata. Prompt wording, relevance decisions, founder approvals and subsequent model behavior remain cooperative/human checks. The fixtures use deterministic trigger and decision rules for a representative dry run; they do not measure live model compliance or cross-client behavior.
- Application builds, product journeys, provider and sandbox calls, native accessibility/performance measurements, memory quality benchmarks, package certification and production deployment were outside this governance verification. Their prerequisites and likely owners appear in the catalogue and audit. The Windows CI file and separate Iron Web runbook were inspected, without claiming an observed pass for application suites.

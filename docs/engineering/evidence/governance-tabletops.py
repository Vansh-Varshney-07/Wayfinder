"""Execute read-only routing checks against concrete Wayfinder scenarios."""

import copy
import json
import tempfile
from pathlib import Path

from jsonschema import Draft202012Validator, FormatChecker


def lookup(entries, case):
    """Resolve factual triggers first, with separate hard and related links."""
    domains = set(case["domains"])
    triggers = set(case["triggers"])
    eligible = {
        key for key, entry in entries.items()
        if entry["domain"] in domains and triggers.intersection(entry["triggers"])
    }
    selected = set()
    queue = list(eligible)
    while queue:
        key = queue.pop()
        if key in selected:
            continue
        selected.add(key)
        queue.extend(entries[key]["depends_on"])
        queue.extend(neighbor for neighbor in entries[key]["related"] if neighbor in eligible)
    return selected


def knowledge_fixture(root, entries, scenario):
    """Round-trip a scoped proposal using disposable data, without touching the catalogue."""
    uiux = scenario["task"] == "UIUX-21"
    template, title, trigger, domain, task = (
        ("UIUX-007", "Restore focus after a dismissed dialog", "restore-dismissed-dialog-focus", "ui-ux", "UIUX-12")
        if uiux else
        ("ART-003", "Restart review after a cancelled export", "interrupted-export-review", "artifacts", "WF-25")
    )
    test = copy.deepcopy(entries[template])
    test.update(
        id="TEST-901",
        title=title,
        approval_status="proposed",
        implementation_status="UNKNOWN",
        approval_basis="Disposable tabletop test. No approved product change.",
        implementation_paths=[],
        triggers=[trigger],
    )
    test_case = dict(scenario, triggers=[trigger], domains=[domain])
    schema_path = root / "docs/engineering-knowledge/requirements.schema.json"
    schema = json.loads(schema_path.read_text(encoding="utf-8"))
    payload = {"version": 1, "task": task, "requirements": [test]}
    Draft202012Validator(schema, format_checker=FormatChecker()).validate(payload)
    scratch_root = Path(tempfile.gettempdir()).resolve()
    scratch = Path(tempfile.mkdtemp(prefix="wayfinder-knowledge-fixture-", dir=scratch_root)).resolve()
    if scratch.parent != scratch_root or not scratch.name.startswith("wayfinder-knowledge-fixture-"):
        raise ValueError("Unexpected disposable fixture directory")
    record = scratch / "requirement.json"
    try:
        record.write_text(json.dumps(payload), encoding="utf-8")
        fresh = json.loads(record.read_text(encoding="utf-8"))["requirements"][0]
        if fresh["approval_status"] != "proposed":
            raise ValueError("Draft fixture gained approval")
        if "TEST-901" not in lookup({**entries, fresh["id"]: fresh}, test_case):
            raise ValueError("New requirement did not resolve by the new trigger")
    finally:
        record.unlink(missing_ok=True)
        scratch.rmdir()


FOUNDER_FLAGS = {
    "new-user-visible-window",
    "new-dependency",
    "new-external-service",
    "retention-policy",
    "schedule-policy",
    "runtime-adoption",
    "material-scope-expansion",
    "approval-policy",
    "design-redesign",
}


def run(task, root, entries, skills, exact_offer):
    cases_path = root / "docs/engineering/evidence/governance-scenarios.json"
    manifest = json.loads(cases_path.read_text(encoding="utf-8"))
    root_instructions = (root / "AGENTS.md").read_text(encoding="utf-8")
    methodology = (root / "docs/engineering/DEVELOPMENT-METHODOLOGY.md").read_text(encoding="utf-8")
    authority = (root / "docs/engineering/AI-AND-FOUNDER-DECISIONS.md").read_text(encoding="utf-8")
    if exact_offer not in root_instructions or "Definition of Done" not in methodology or "Founder with authority" not in authority:
        raise ValueError("Could not load instruction, methodology or decision routing")
    chosen_cases = [case for case in manifest["cases"] if case["task"] == task]
    if len({case["id"] for case in chosen_cases}) != len(chosen_cases):
        raise ValueError(f"{task}: duplicate scenario ID")
    if task == "UIUX-21":
        for path in (
            "design.md",
            "docs/design/COMPONENT-INVENTORY.md",
            "docs/engineering-knowledge/requirements/ui-ux.json",
            "docs/engineering/SKILL-REGISTRY.md",
        ):
            if path not in root_instructions or not (root / path).is_file():
                raise ValueError(f"Missing UI/UX routing context: {path}")
    for case in chosen_cases:
        requirement_ids = lookup(entries, case)
        missing = set(case["expected_requirements"]) - requirement_ids
        if missing:
            raise ValueError(f"{case['id']}: missing {sorted(missing)}")
        mode = case["mode"]
        offer_count = int(mode in {"accepted", "declined", "expanded"})
        extended = mode in {"accepted", "explicit"}
        if mode == "remember":
            selected_skills = {"wayfinder-knowledge-maintenance"}
            knowledge_fixture(root, entries, case)
        else:
            selected_skills = {skill for key in requirement_ids for skill in entries[key]["skill_ids"]}
        if extended:
            selected_skills.add("automatic-change-impact-analysis")
        if set(case["expected_skills"]) - selected_skills:
            raise ValueError(f"{case['id']}: expected skill missing")
        if set(case["excluded_skills"]) & selected_skills:
            raise ValueError(f"{case['id']}: irrelevant skill selected")
        for skill in selected_skills:
            path = root / skills[skill]["path"]
            if not path.is_file():
                raise ValueError(f"{case['id']}: discovered missing skill {path}")
        founder_hold = case["decision_change"] in FOUNDER_FLAGS
        if founder_hold != case["expected_founder_hold"]:
            raise ValueError(f"{case['id']}: incorrect authority route")
        if offer_count != case["expected_offers"] or extended != case["expected_extended"]:
            raise ValueError(f"{case['id']}: incorrect offer or invocation route")
        if mode == "declined" and not requirement_ids:
            raise ValueError("Decline lost applicable safeguards")
        if mode == "expanded" and not founder_hold:
            raise ValueError("Material expansion lost its approval hold")
        if not case["safeguard"] or not case["read_when"]:
            raise ValueError(f"{case['id']}: missing safety/evidence notes")
        if task == "UIUX-21" and (len(set(case["checks"])) < 2 or not any(
            entries[key]["domain"] == "ui-ux" for key in requirement_ids
        )):
            raise ValueError(f"{case['id']}: UI/UX verification or requirements missing")
        print(
            f"  {case['id']}: {len(requirement_ids)} requirement candidates, "
            f"{len(selected_skills)} skills, offers={offer_count}, analysis={extended}, "
            f"founder_hold={founder_hold}, mutation=none"
        )
    return len(chosen_cases)

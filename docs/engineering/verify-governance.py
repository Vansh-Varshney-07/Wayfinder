"""Read-only checks and tabletop routing for Wayfinder's governance documents."""

import argparse
import copy
import hashlib
import json
import re
import subprocess
import sys
from collections import Counter
from pathlib import Path
from urllib.parse import unquote, urlsplit

import yaml
from jsonschema import Draft202012Validator, FormatChecker


ROOT = Path(__file__).resolve().parents[2]
ENGINEERING = ROOT / "docs/engineering"
EVIDENCE = ENGINEERING / "evidence"
KNOWLEDGE = ROOT / "docs/engineering-knowledge"
RESEARCH = ROOT / "docs/research"
HANDBOOK = RESEARCH / "original/deep-research-report.md"
UIUX_HANDBOOK = RESEARCH / "original/ui-ux-engineering-handbook.md"
UIUX_LEDGER = ROOT / "TASKS-UIUX.md"
OFFER = (
    "Do you want me to run Automatic Change-Impact Analysis for this change "
    "to identify additional requirements, edge cases, dependencies, risks "
    "and testing obligations?"
)
BASELINE = "a8dc6f38f982dc555489c4669b775531525163a3"
UIUX_BASELINE = "f42effe2951f73415ff58b597390bed295f02e69"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def read(path):
    return path.read_text(encoding="utf-8")


def json_file(path):
    def unique_fields(pairs):
        result = {}
        for name, value in pairs:
            require(name not in result, f"{path}: duplicate field {name}")
            result[name] = value
        return result

    return json.loads(read(path), object_pairs_hook=unique_fields)


def index_records(rows, key):
    ids = [entry[key] for entry in rows]
    require(len(set(ids)) == len(ids), f"Duplicate {key}: {Counter(ids)}")
    return dict(zip(ids, rows))


def check_acyclic(edges, label):
    complete = set()
    active = set()

    def visit(key):
        require(key in edges, f"{label}: unknown reference {key}")
        require(key not in active, f"{label}: cycle at {key}")
        if key in complete:
            return
        active.add(key)
        for child in edges[key]:
            visit(child)
        active.remove(key)
        complete.add(key)

    for key in edges:
        visit(key)


def check_file_refs(path, target):
    parts = urlsplit(target.removeprefix("<").removesuffix(">"))
    if parts.scheme or parts.netloc:
        return
    dest = (path.parent / unquote(parts.path)).resolve() if parts.path else path
    require(dest.is_relative_to(ROOT), f"{path}: path leaves repository: {target}")
    require(dest.exists(), f"{path}: missing path {target}")
    if not parts.fragment or dest.suffix.lower() != ".md":
        return
    content = read(dest)
    header = re.findall(r"^#{1,6} (.+)$", content, re.M)
    slug = lambda s: re.sub(r"[^\w\- ]", "", s.lower()).replace(" ", "-")
    anchors = set(map(slug, header)) | set(re.findall(r'<a id="([^"]+)"', content))
    if re.fullmatch(r"L\d+", parts.fragment):
        require(0 < int(parts.fragment[1:]) <= len(content.splitlines()), f"Invalid line {target}")
        return
    require(unquote(parts.fragment) in anchors, f"{path}: missing anchor {target}")


def check_document_links():
    documents = [
        ROOT / "TASKS.md",
        UIUX_LEDGER,
        ROOT / "AGENTS.md",
        *list((ROOT / ".agents/skills").rglob("*.md")),
        *list((ROOT / "docs/design").rglob("*.md")),
        *list(ENGINEERING.rglob("*.md")),
        *list(KNOWLEDGE.rglob("*.md")),
        *list(RESEARCH.rglob("*.md")),
    ]
    count = 0
    for path in documents:
        if path in {HANDBOOK, UIUX_HANDBOOK}:
            continue
        for target in re.findall(r"\]\((<[^>]+>|[^\s()]+)\)", read(path)):
            check_file_refs(path, target)
            count += 1
    return count


def load_requirements(through=None):
    schema = json_file(KNOWLEDGE / "requirements.schema.json")
    Draft202012Validator.check_schema(schema)
    validator = Draft202012Validator(schema, format_checker=FormatChecker())
    catalogue = json_file(KNOWLEDGE / "catalogue.json")
    entries = []
    for group in catalogue["domains"]:
        if through is not None and (
            not group["task"].startswith("WF-") or int(group["task"][-2:]) > through
        ):
            continue
        payload = json_file(KNOWLEDGE / group["path"])
        require(payload["task"] == group["task"], f"Wrong task in {group['path']}")
        validator.validate(payload)
        entries.extend(payload["requirements"])
    return index_records(entries, "id")


def decision_evidence(entry):
    if entry["approval_status"] == "approved":
        require(
            entry["approval_basis"].strip()
            and entry["decision_refs"]
            and entry["decision_authority"] != "founder-decision",
            f"Unsupported approval {entry['id']}",
        )
    if entry["implementation_status"] == "IMPLEMENTED":
        require(entry["implementation_paths"], f"No implementation evidence {entry['id']}")
    if entry["test_status"] == "existing-check":
        require(entry["test_paths"], f"No test path {entry['id']}")


def schema_self_checks():
    schema = json_file(KNOWLEDGE / "requirements.schema.json")
    validator = Draft202012Validator(schema, format_checker=FormatChecker())
    group = json_file(KNOWLEDGE / "requirements/desktop-and-interaction.json")
    example = copy.deepcopy(group)
    example["requirements"] = example["requirements"][:1]
    validator.validate(example)
    missing = copy.deepcopy(example)
    del missing["requirements"][0]["triggers"]
    require(not validator.is_valid(missing), "Missing field passed schema")
    bad = copy.deepcopy(example)
    bad["requirements"][0]["implementation_status"] = "APPROVED"
    require(not validator.is_valid(bad), "Approval passed as implementation status")
    invalid_date = copy.deepcopy(example)
    invalid_date["requirements"][0]["last_reviewed"] = "2026-13-20"
    require(not validator.is_valid(invalid_date), "Invalid date passed schema")
    denied_cases = (
        lambda: index_records(example["requirements"] * 2, "id"),
        lambda: check_acyclic({"REQ-001": ["REQ-002"]}, "fixture"),
        lambda: check_acyclic({"REQ-001": ["REQ-002"], "REQ-002": ["REQ-001"]}, "fixture"),
        lambda: decision_evidence(
            dict(example["requirements"][0], approval_status="approved", decision_refs=[])
        ),
    )
    for check in denied_cases:
        try:
            check()
        except ValueError:
            continue
        raise ValueError("A bad ID, dependency or approval fixture passed")


def check_archive():
    data = HANDBOOK.read_bytes()
    expected = "470dbbb3d8fa64a49683f9219d002606307a4595ace57b64877b65b07c8339d3"
    require(hashlib.sha256(data).hexdigest() == expected, "Handbook SHA-256 mismatch")
    ids = re.findall(rb"^\| ((?:DESK|AI|MEM)-\d{3}) \|", data, re.M)
    require(len(ids) == len(set(ids)) == 40, "Expected 40 unique original IDs")
    return {item.decode("ascii") for item in ids}


def check_tasks():
    text = read(ROOT / "TASKS.md")
    expected = {f"WF-{n:02}" for n in range(1, 45)}
    tasks = re.findall(r"^### (WF-\d{2}) — ", text, re.M)
    statuses = re.findall(r"^\| (WF-\d{2}) \| [^|]+ \| ([^|]+) \|", text, re.M)
    require(set(tasks) == expected and len(tasks) == 44, "Task definitions missing or duplicated")
    require({item[0] for item in statuses} == expected and len(statuses) == 44, "Status rows missing or duplicated")
    require(len(re.findall(r"^\| §\d+ L", text, re.M)) == 15, "Master coverage rows missing")
    dependencies = {}
    for section in re.split(r"(?=^### WF-\d{2} — )", text, flags=re.M)[1:]:
        task = section.split(" ", 2)[1]
        field = re.search(r"^\- \*\*Dependencies\*\* — (.+)$", section, re.M)
        require(field is not None, f"Missing dependency field in {task}")
        dependencies[task] = re.findall(r"WF-\d{2}", field[1])
        require(all(dependency < task for dependency in dependencies[task]), f"Out-of-order dependency {task}")
    check_acyclic(dependencies, "tasks")
    return dict(statuses)


def check_research_links():
    sources = index_records(json_file(RESEARCH / "sources/index.json")["sources"], "id")
    findings = index_records(json_file(RESEARCH / "synthesis/finding-map.json")["findings"], "finding_id")
    require(len(sources) == len({record["url"] for record in sources.values()}), "Duplicate source links")
    for source in sources.values():
        require(urlsplit(source["url"]).scheme == "https", f"Invalid source URL: {source['id']}")
        for field in ("title", "publisher", "locator", "publication", "version", "verified", "authority"):
            require(source[field].strip(), f"Missing source metadata: {source['id']} {field}")
        require(all(key in findings for key in source["finding_ids"]), f"Bad finding join {source['id']}")
    for finding in findings.values():
        check_file_refs(RESEARCH / "README.md", finding["path"])
        require(finding["source_ids"], f"No source for {finding['finding_id']}")
        for key in finding["source_ids"]:
            require(
                key in sources and finding["finding_id"] in sources[key]["finding_ids"],
                f"Missing reverse finding/source join {key}: {finding['finding_id']}",
            )
    return sources, findings


def check_catalogue():
    entries = load_requirements()
    sources, findings = check_research_links()
    require(check_archive() <= entries.keys(), "Missing handbook IDs in catalogue")
    for entry in entries.values():
        decision_evidence(entry)
        for file in (*entry["implementation_paths"], *entry["test_paths"], *entry["decision_refs"]):
            require((ROOT / file).exists(), f"{entry['id']}: missing file {file}")
        require(set(entry["related"]) <= entries.keys(), f"{entry['id']}: unknown related ID")
        require(set(entry["source_ids"]) <= sources.keys(), f"{entry['id']}: unknown source")
        for finding_id in entry["finding_ids"]:
            finding = findings[finding_id]
            require(entry["id"] in finding["requirement_ids"], f"{finding_id}: missing reverse requirement")
            require(set(finding["source_ids"]) <= set(entry["source_ids"]), f"{entry['id']}: missing source join")
    for key, finding in findings.items():
        reverse = {entry["id"] for entry in entries.values() if key in entry["finding_ids"]}
        require(reverse and reverse == set(finding["requirement_ids"]), f"Incomplete finding join {key}")
    check_acyclic({key: value["depends_on"] for key, value in entries.items()}, "required dependencies")
    product = set(re.findall(r"\bWF-NFR-\d{2}\b", read(ROOT / "Wayfinder_PRD_v1.0.md")))
    cited = re.findall(r"^\| (WF-NFR-\d{2}) \| ([^|]+) \|", read(KNOWLEDGE / "product-references.md"), re.M)
    require({item[0] for item in cited} == product, "Missing PRD NFR mapping")
    for _, row in cited:
        require(set(re.findall(r"\b[A-Z]+-\d{3}\b", row)) <= entries.keys(), f"Unknown NFR reference {row}")
    return entries


def read_skills():
    return index_records(json_file(ENGINEERING / "skills.json")["skills"], "id")


def check_skills(task=None):
    skills = read_skills()
    selected = [rule for rule in skills.values() if task is None or task in rule["tasks"]]
    require(selected, f"No skills for {task}")
    for rule in selected:
        path = ROOT / rule["path"]
        require(path.parent.name == rule["id"] and path.name == "SKILL.md", f"Invalid skill path {path}")
        text = read(path)
        parts = text.split("---\n", 2)
        require(len(parts) == 3 and not parts[0], f"Invalid frontmatter {path}")
        meta = yaml.safe_load(parts[1])
        require(meta["name"] == rule["id"] and len(meta["description"]) >= 18, f"Invalid name/description {path}")
        require("[]" not in meta["description"], f"Unfinished skill {path}")
        require("## " in parts[2] and len(parts[2].split()) > 90, f"Incomplete skill instructions {path}")
    if task is None:
        capabilities = [cap for rule in skills.values() for cap in rule["caps"]]
        require(set(range(1, 24)) <= set(capabilities) and len(capabilities) == len(set(capabilities)), "Capabilities missing or duplicated")
        edges = {k: v["routes"] for k, v in skills.items()}
        edges["automatic-change-impact-analysis"] = sorted(k for k in skills if k != "automatic-change-impact-analysis")
        check_acyclic(edges, "skill routing")
    return skills


def check_source_joins():
    sources, _ = check_research_links()
    entries = check_catalogue()
    skills = check_skills()
    for key, source in sources.items():
        reverse = [entry for entry in entries.values() if key in entry["source_ids"]]
        require({row["id"] for row in reverse} == set(source["requirement_ids"]), f"Bad requirement join {key}")
        require({skill for row in reverse for skill in row["skill_ids"]} <= skills.keys(), f"Unknown skill join {key}")
        require({skill for row in reverse for skill in row["skill_ids"]} == set(source["skill_ids"]), f"Bad skill join {key}")


def check_application_diff():
    tracked = subprocess.check_output(
        ["git", "diff", "--name-only", BASELINE, "--"], cwd=ROOT, text=True
    ).splitlines()
    require(set(tracked) <= {"TASKS.md", "AGENTS.md"} or all(
        path.startswith(("docs/", ".agents/skills/")) or path in {"TASKS.md", "AGENTS.md"}
        for path in tracked
    ), f"Tracked application or authoritative documents changed: {tracked}")
    added = subprocess.check_output(
        ["git", "ls-files", "--others", "--exclude-standard"], cwd=ROOT, text=True
    ).splitlines()
    require(all(
        path.startswith(("docs/", ".agents/skills/")) or path in {"TASKS.md", "AGENTS.md"}
        for path in added
    ), f"Untracked file outside governance scope: {added}")


def check_root():
    text = read(ROOT / "AGENTS.md")
    mandatory = (
        "MANDATORY: Before performing any task, planning, research, implementation, debugging, "
        "refactoring, file modification or other action related to Wayfinder, read and follow the "
        "current root AGENTS.md and any applicable scoped agent instructions. Do not proceed with "
        "repository modifications until the relevant instructions and mandatory supporting documents "
        "have been loaded."
    )
    require(mandatory in text[:600], "Missing prominent mandatory entry point")
    require(text.count(OFFER) == 1, "Expected one exact analysis offer")
    routes = (
        "Wayfinder_PRD_v1.0.md", "ARCHITECTURE.md", "design.md", "database.md",
        "documentation-roadmap.md", "DEVELOPMENT-METHODOLOGY.md", "AI-AND-FOUNDER-DECISIONS.md",
        "engineering-knowledge/catalogue.json", "automatic-change-impact-analysis/SKILL.md",
        "SKILL-REGISTRY.md", "research/README.md", "DOCUMENTATION-AUDIT.md",
    )
    require(all(route in text for route in routes), "Missing required direct route in AGENTS.md")
    require(len(text.encode("utf-8")) < 32768, "Root instructions exceed default project limit")


def check_tabletops(task):
    from importlib.util import module_from_spec, spec_from_file_location

    path = EVIDENCE / "governance-tabletops.py"
    spec = spec_from_file_location("tabletops", path)
    tabletop = module_from_spec(spec)
    spec.loader.exec_module(tabletop)
    return tabletop.run(task, ROOT, check_catalogue(), check_skills(), OFFER)


def check_uiux_scope():
    tracked = subprocess.check_output(
        ["git", "diff", "--name-only", "--no-renames", UIUX_BASELINE], cwd=ROOT, text=True
    ).splitlines()
    untracked = subprocess.check_output(
        ["git", "ls-files", "--others", "--exclude-standard"], cwd=ROOT, text=True
    ).splitlines()
    outside = [
        path for path in tracked + untracked
        if path not in {"AGENTS.md", "TASKS-UIUX.md", "design.md"}
        and not path.startswith(("docs/", ".agents/skills/"))
    ]
    require(not outside, f"Outside the UI/UX governance change: {outside}")
    print("  UI/UX governance-only scope checked against the pinned checkout")


def check_uiux():
    entries = check_catalogue()
    skills = check_skills()
    check_source_joins()
    check_root()
    archive = UIUX_HANDBOOK.read_bytes()
    digest = "f5c1fc34964a38311c5cce8c656cc5983d7cfd094baceb85b6928fe24f90c2ec"
    require(hashlib.sha256(archive).hexdigest() == digest, "UI/UX handbook SHA-256 mismatch")
    original_ids = re.findall(rb"(?m)^\| (UX-[A-Z0-9]+-\d{3}) \|", archive)
    require(len(original_ids) == len(set(original_ids)) == 37, "Expected 37 unique UI/UX handbook IDs")
    crosswalk = read(RESEARCH / "synthesis/ui-ux-handbook-crosswalk.md")
    rows = re.findall(r"^\| (UX-[A-Z0-9]+-\d{3}) \| ([^|]+) \|", crosswalk, re.M)
    require(len(rows) == len(original_ids), "Missing or duplicate UI/UX crosswalk rows")
    require({key.encode("ascii") for key, _ in rows} == set(original_ids), "Wrong UI/UX crosswalk IDs")
    for key, targets in rows:
        requested = {value.strip() for value in targets.split(",")}
        require(requested <= entries.keys(), f"{key}: crosswalk target missing")

    registry = json_file(ENGINEERING / "skills.json")
    capabilities = index_records(registry["ui_ux_capabilities"], "id")
    require(capabilities.keys() == set(range(1, 14)), "Incomplete UI/UX capability coverage")
    require(all(row["skill_id"] in skills for row in capabilities.values()), "Unknown UI/UX skill owner")
    root = read(ROOT / "AGENTS.md")
    require(all(route in root for route in (
        "requirements/ui-ux.json",
        "COMPONENT-INVENTORY.md",
        "#uiux-development-and-verification",
        "#uiux-capability-owners",
        "#uiux-decision-authority",
    )), "Missing required UI/UX route")
    impact = ROOT / skills["automatic-change-impact-analysis"]["path"]
    invocation = yaml.safe_load(read(impact.parent / "agents/openai.yaml"))
    require(invocation["policy"]["allow_implicit_invocation"] is False, "UI/UX analysis must respect consent")
    require("wayfinder-ui-ux" in skills["automatic-change-impact-analysis"]["routes"], "Missing impact route")
    require(read(impact).count(OFFER) == 1, "UI/UX analysis must use the existing offer once")

    schema = json_file(KNOWLEDGE / "requirements.schema.json")
    validator = Draft202012Validator(schema, format_checker=FormatChecker())
    group = json_file(KNOWLEDGE / "requirements/ui-ux.json")
    for field in ("severity", "exceptions"):
        fixture = copy.deepcopy(group)
        del fixture["requirements"][0][field]
        require(not validator.is_valid(fixture), f"UI/UX schema accepted missing {field}")
    design = ROOT / "design.md"
    section = read(design).split("## Design context for implementation\n", 1)[1].split("\n## ", 1)[0]
    for target in re.findall(r"\]\((<[^>]+>|[^\s()]+)\)", section):
        check_file_refs(design, target)

    ledger = read(UIUX_LEDGER)
    tasks = re.findall(r"^### (UIUX-\d{2}) .+$", ledger, re.M)
    require(tasks == [f"UIUX-{number:02}" for number in range(23)], "Incomplete UI/UX ledger")
    for identifier, block in zip(tasks, re.split(r"^### UIUX-\d{2} .+$", ledger, flags=re.M)[1:], strict=True):
        dependencies = re.search(r"^- \*\*Dependencies\*\* .+$", block, re.M)
        require(dependencies is not None, f"{identifier}: missing dependencies")
        require(all(dependency < identifier and dependency in tasks for dependency in
                    re.findall(r"UIUX-\d{2}", dependencies[0])), f"{identifier}: invalid dependencies")
        require("**Status** · Complete" in block, f"{identifier}: open status")
        if identifier != "UIUX-00":
            note = EVIDENCE / f"{identifier}.md"
            require(note.is_file() and identifier in read(note)[:100], f"{identifier}: missing evidence")
    links = check_document_links()
    count = check_tabletops("UIUX-21")
    require(count == 14, "Expected 14 UI/UX scenarios")
    print(f"UIUX | {len(group['requirements'])} requirements, 37 crosswalk rows, 13 capabilities, {count} scenarios, {links} Markdown links")


def check_task(number, setup_scope=False):
    identifier = f"WF-{number:02}"
    note = EVIDENCE / f"{identifier}.md"
    require(note.is_file() and identifier in read(note)[:100], f"{identifier}: missing evidence note")
    if number == 1:
        baseline_paths = subprocess.check_output(
            ["git", "ls-tree", "-r", "--name-only", BASELINE], cwd=ROOT, text=True
        ).splitlines()
        require(len(baseline_paths) == 48, "Unexpected checkout baseline")
        require(sum(path.endswith("Cargo.lock") for path in baseline_paths) == 2, "Expected two crate locks")
    elif number == 2:
        require("D1–D41" in read(note) and "410 files" in read(note), "Authority scope missing from note")
    elif number == 3:
        check_archive()
        require(len(re.findall(r"^\| §\d+ L", read(note), re.M)) == 15, "Intake master coverage incomplete")
    elif number == 4:
        audit = read(ENGINEERING / "DOCUMENTATION-AUDIT.md")
        require(len(re.findall(r"^\| (?:0[1-9]|1[0-5]) ", audit, re.M)) == 15, "Roadmap audit incomplete")
        require("Placement and ownership" in audit, "Missing ownership map")
    elif number == 5:
        check_archive()
        require("Reproducible searches" in read(RESEARCH / "coverage-matrix.md"), "Missing method route")
    elif 6 <= number <= 18:
        hits = [p for p in (RESEARCH / "extended").glob("*.md") if f"WF-{number:02} ·" in read(p)]
        require(len(hits) == 1, f"{identifier}: no unique domain report")
        data = read(hits[0])
        require(data.count("**Verification case.**") >= 4 and "## Open evidence" in data, f"{identifier}: missing checks or gaps")
    elif number == 19:
        sources, _ = check_research_links()
        require(sources, "Empty source index")
    elif number == 20:
        require(len(check_archive()) == 40, "Source ID coverage")
        map_rows = re.findall(r"^\| ((?:DESK|AI|MEM)-\d{3}) \|", read(RESEARCH / "synthesis/handbook-crosswalk.md"), re.M)
        require(set(map_rows) == check_archive(), "Missing original crosswalk row")
        check_research_links()
    elif number == 21:
        schema_self_checks()
    elif 22 <= number <= 26:
        entries = load_requirements(number)
        for item in entries.values():
            decision_evidence(item)
        if number == 26:
            check_catalogue()
    elif number == 27:
        require("stale draft" in read(ENGINEERING / "AI-AND-FOUNDER-DECISIONS.md"), "Missing authority precedence")
    elif number in (28, 29):
        procedure = read(ENGINEERING / "DEVELOPMENT-METHODOLOGY.md")
        heading = "## Intake and readiness" if number == 28 else "## Definition of Done"
        require(heading in procedure, f"Missing methodology section {heading}")
    elif number == 30:
        skills = read_skills()
        capabilities = [cap for rule in skills.values() for cap in rule["caps"]]
        require(set(range(1, 24)) <= set(capabilities) and len(capabilities) == len(set(capabilities)), "Registry coverage")
    elif 31 <= number <= 37:
        check_skills(number)
        if number == 37:
            path = read_skills()["automatic-change-impact-analysis"]["path"]
            policy = yaml.safe_load(read((ROOT / path).parent / "agents/openai.yaml"))
            require(policy["policy"]["allow_implicit_invocation"] is False, "Analysis consent misconfigured")
            require(OFFER in read(ROOT / path), "Analysis wording missing")
    elif number == 38:
        check_source_joins()
    elif number == 39:
        check_root()
    elif number == 40:
        check_tasks()
        if setup_scope:
            check_application_diff()
        count = check_document_links()
        print(f"  {count} Markdown links checked, including local targets and anchors")
    elif 41 <= number <= 43:
        count = check_tabletops(number)
        require(count >= 4, f"{identifier}: missing scenarios")
    elif number == 44:
        report = read(ENGINEERING / "COMPLETION-REPORT.md")
        require("Scope and status" in report and "Outstanding decisions" in report, "Incomplete final report")
    print(f"{identifier} | evidence check passed")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--task", choices=[f"WF-{number:02}" for number in range(1, 45)])
    mode.add_argument("--through", type=int, choices=range(1, 45), default=44)
    mode.add_argument("--uiux", action="store_true", help="Check UI/UX governance and dry runs")
    parser.add_argument("--setup-scope", action="store_true", help="Check the initial governance diff against its pinned product baseline")
    parser.add_argument("--uiux-scope", action="store_true", help="Check the UI/UX setup diff against its pinned baseline")
    args = parser.parse_args()
    sys.dont_write_bytecode = True
    if args.uiux:
        try:
            check_uiux()
            if args.uiux_scope:
                check_uiux_scope()
        except (ValueError, KeyError, FileNotFoundError) as exc:
            parser.exit(1, f"UIUX | {exc}\n")
        return
    if args.uiux_scope:
        parser.error("--uiux-scope requires --uiux")
    selection = [int(args.task[-2:])] if args.task else range(1, args.through + 1)
    for number in selection:
        try:
            check_task(number, setup_scope=args.setup_scope)
        except (ValueError, KeyError, FileNotFoundError) as exc:
            parser.exit(1, f"WF-{number:02} | {exc}\n")


if __name__ == "__main__":
    main()

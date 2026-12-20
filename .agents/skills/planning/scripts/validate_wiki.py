#!/usr/bin/env python3
"""Validate a planning wiki against the PLN rubric (references/rubric.md).

Every finding carries a stable `PLN-*` rule ID and a severity. `error` findings fail the run; `warning` findings are
reported only. The state machine the rules enforce is defined, with proofs, in references/states.md.
"""

from __future__ import annotations

import argparse
import re
from dataclasses import dataclass
from pathlib import Path


ALLOWED_DIFFICULTIES = {"high", "low", "medium", "mixed", "not-assessed"}
ALLOWED_EXECUTION = {"coordination", "phased"}
ALLOWED_IMPACTS = {"critical", "high", "low", "medium", "not-assessed"}
ALLOWED_OS_LABELS = {
    "os:android",
    "os:debian",
    "os:fedora",
    "os:freebsd",
    "os:ios",
    "os:ipados",
    "os:linux",
    "os:macos",
    "os:red-hat",
    "os:ubuntu",
    "os:windows",
}
EPIC_CODE_PATTERN = re.compile(r"^E-[A-Z]{2,6}$")
EXECUTABLE_WORK = {"in-progress", "ready", "waiting-on-validation"}
FIELD_PATTERN = re.compile(r"^- ([A-Za-z ]+):\s*(.*)$", re.MULTILINE)
LINK_PATTERN = re.compile(r"\[[^\]]*\]\(([^)]+)\)")
PHASE_HEADING_PATTERN = re.compile(r"^## ([A-Z][A-Z0-9]*-\d{2}[A-Z]?) [—-] (.+)$", re.MULTILINE)
PHASE_ID_PATTERN = re.compile(r"\b[A-Z][A-Z0-9]*-\d{2}[A-Z]?\b")
PROPOSED = "proposed"
REQUIRED_PHASE_FIELDS = {
    "Budget",
    "Exact write set",
    "Focused validation",
    "Handoff",
    "Outcome",
    "Prerequisites",
    "Primary integration lock",
    "Status",
}
REQUIRED_PLAN_FIELDS = {
    "description",
    "difficulty",
    "execution",
    "impact",
    "package",
    "status",
    "tags",
    "title",
    "type",
}
# Phase statuses in urgency order, most urgent first. A plan's status is the first of these that any phase holds.
URGENCY = ("in-progress", "ready", "blocked", "waiting-on-validation", "planned")
ALLOWED_PHASE_STATUSES = set(URGENCY)
ALLOWED_PLAN_STATUSES = ALLOWED_PHASE_STATUSES | {PROPOSED}
# The rubric: rule ID -> (severity, summary). references/rubric.md mirrors this table; test_rubric.py checks both.
RULES = {
    "PLN-DEP-01": ("error", "A prerequisite phase ID names an existing phase"),
    "PLN-DEP-02": ("error", "A prerequisite never names a phase of a proposed plan"),
    "PLN-DEP-03": ("warning", "A ready, in-progress or waiting phase names no remaining phase as a prerequisite"),
    "PLN-DEP-04": ("warning", "Phase prerequisites are acyclic"),
    "PLN-EPIC-01": ("error", "An Epic uses coordination execution and has no phases or phase budget"),
    "PLN-EPIC-02": ("error", "An Epic has a unique `code` of `E-` and two to six uppercase letters; executable plans have none"),
    "PLN-EPIC-03": ("error", "An Epic's status is derived from its executable child plans"),
    "PLN-META-01": ("error", "Required front matter is present"),
    "PLN-META-02": ("error", "Difficulty, impact and execution use allowed values"),
    "PLN-META-03": ("error", "`package` is a non-empty list"),
    "PLN-META-04": ("error", "Operating-system tags use canonical `os:` labels"),
    "PLN-META-05": ("error", "Phased plans set `phase_budget_hours: 5`"),
    "PLN-PHASE-01": ("error", "A phased plan that is not proposed has at least one phase"),
    "PLN-PHASE-02": ("error", "A phase of a plan that is not proposed has every required field"),
    "PLN-PHASE-03": ("error", "A phase budget is positive and at most five active hours"),
    "PLN-PHASE-04": ("error", "An exact write set is resolved and has no glob"),
    "PLN-PHASE-05": ("error", "Phase IDs are unique across the wiki"),
    "PLN-PORT-01": ("error", "The portfolio count matches executable plans that are not proposed"),
    "PLN-PORT-02": ("error", "Proposed plans follow every other plan in the Order table"),
    "PLN-PORT-03": ("error", "The top 10 table lists no proposed plan or Epic"),
    "PLN-PRUNE-01": ("error", "No checked checklist items remain"),
    "PLN-PRUNE-02": ("error", "No Completed or Done sections remain"),
    "PLN-STAT-01": ("error", "A plan status is one of the plan statuses"),
    "PLN-STAT-02": ("error", "A phase status is one of the phase statuses; `proposed` is a plan status only"),
    "PLN-STAT-03": ("error", "A plan's status equals the status derived from its phases"),
    "PLN-STAT-04": ("error", "A proposed plan has no ready, in-progress or waiting phase"),
    "PLN-WIKI-01": ("error", "Internal links resolve"),
    "PLN-WIKI-02": ("error", "A plan is listed in its nearest index and in every portfolio guide"),
    "PLN-WIKI-03": ("error", "Non-Markdown artifacts live in an adjacent `_assets` directory"),
    "PLN-WIKI-04": ("error", "A folder-format plan has one entrypoint"),
}


@dataclass(frozen=True)
class Finding:
    message: str
    path: str
    rule: str

    @property
    def severity(self) -> str:
        return RULES[self.rule][0]

    def __str__(self) -> str:
        return f"{self.path}: {self.severity}[{self.rule}] {self.message}"


@dataclass(frozen=True)
class Phase:
    fields: dict[str, str]
    identifier: str
    title: str


@dataclass(frozen=True)
class Plan:
    fields: dict[str, object]
    path: Path
    phases: tuple[Phase, ...]
    text: str

    @property
    def coordination(self) -> bool:
        return self.fields.get("execution") == "coordination"

    @property
    def status(self) -> str:
        """Derived status: `proposed` as declared, otherwise the most urgent phase status (D0)."""
        return PROPOSED if self.proposed else derive([phase.fields.get("Status", "") for phase in self.phases])

    @property
    def executable(self) -> bool:
        return self.fields.get("execution") == "phased" and not self.proposed

    @property
    def proposed(self) -> bool:
        return self.fields.get("status") == PROPOSED and not self.coordination


def derive(statuses: list[str]) -> str:
    """Most urgent status held, or `planned` when none is held (references/states.md, D0)."""
    return next((status for status in URGENCY if status in statuses), "planned")


def derive_epic(children: list[str]) -> str:
    """Most urgent status among executable children, or `proposed` when there are none (E0)."""
    executable = [status for status in children if status != PROPOSED]
    return derive(executable) if executable else PROPOSED


def _clean_scalar(value: str) -> str:
    cleaned = value.strip()
    if len(cleaned) >= 2 and cleaned[0] == cleaned[-1] and cleaned[0] in {'"', "'"}:
        return cleaned[1:-1]
    return cleaned


def _frontmatter(text: str) -> dict[str, object]:
    if not text.startswith("---\n"):
        return {}
    boundary = text.find("\n---\n", 4)
    if boundary < 0:
        return {}
    fields: dict[str, object] = {}
    current: str | None = None
    for line in text[4:boundary].splitlines():
        field = re.match(r"^([A-Za-z_][A-Za-z0-9_-]*):(?:\s*(.*))?$", line)
        if field:
            current = field.group(1)
            raw = (field.group(2) or "").strip()
            if raw.startswith("[") and raw.endswith("]"):
                fields[current] = [_clean_scalar(item) for item in raw[1:-1].split(",") if item.strip()]
            else:
                fields[current] = _clean_scalar(raw) if raw else []
            continue
        item = re.match(r"^\s+-\s+(.+)$", line)
        if item and current:
            existing = fields.get(current)
            values = existing if isinstance(existing, list) else []
            fields[current] = [*values, _clean_scalar(item.group(1))]
    return fields


def _link_targets(plan: Plan) -> list[tuple[str, Path]]:
    targets = []
    for raw_target in LINK_PATTERN.findall(plan.text):
        target = raw_target.strip().strip("<>").split("#", 1)[0].split("?", 1)[0]
        if not target or target.startswith(("#", "http://", "https://", "mailto:")):
            continue
        targets.append((raw_target, (plan.path.parent / target).resolve()))
    return targets


def _parse_phases(text: str) -> tuple[Phase, ...]:
    section = text.partition("# Execution phases")[2]
    matches = list(PHASE_HEADING_PATTERN.finditer(section))
    return tuple(
        Phase(
            fields={key: value.strip() for key, value in FIELD_PATTERN.findall(section[match.end() : matches[index + 1].start() if index + 1 < len(matches) else None])},
            identifier=match.group(1),
            title=match.group(2).strip(),
        )
        for index, match in enumerate(matches)
    )


def _plan_files(wiki: Path) -> tuple[Path, ...]:
    return tuple(
        sorted(
            path
            for path in wiki.rglob("*.md")
            if _frontmatter(path.read_text(encoding="utf-8")).get("type") in {"Plan", "Epic"}
        )
    )


def _read_plan(path: Path) -> Plan:
    text = path.read_text(encoding="utf-8")
    return Plan(fields=_frontmatter(text), path=path, phases=_parse_phases(text), text=text)


def _table_links(markdown: str, header: tuple[str, str]) -> list[str]:
    """Link targets in the second column of every table whose first two headers match, in row order."""
    links: list[str] = []
    in_table = False
    for line in markdown.splitlines():
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if line.strip().startswith("|") and len(cells) > 1 and (cells[0].lower(), cells[1].lower()) == header:
            in_table = True
            continue
        if not line.strip().startswith("|"):
            in_table = False
            continue
        target = LINK_PATTERN.search(cells[1]) if in_table and len(cells) > 1 else None
        if target:
            links.append(target.group(1).split("#", 1)[0])
    return links


def _membership(plan: Plan, label: str, wiki: Path) -> list[Finding]:
    relative = plan.path.relative_to(wiki).as_posix()
    folder_plan = plan.path.name == "index.md"
    nearest_dir = plan.path.parent.parent if folder_plan else plan.path.parent
    nearest_link = plan.path.relative_to(nearest_dir).as_posix()
    candidates = (
        (nearest_dir / "index.md", nearest_link, "nearest index"),
        (wiki / "index.md", relative, "portfolio index"),
        (wiki / "parallel-execution.md", relative, "parallel guide"),
        (wiki / "plan-network.md", relative, "dependency network"),
    )
    return [
        Finding(f"missing from {name}", label, "PLN-WIKI-02")
        for path, needle, name in candidates
        if path.exists() and needle not in path.read_text(encoding="utf-8")
    ]


def _phase_findings(plan: Plan, phase: Phase, label: str) -> list[Finding]:
    where = f"{label}:{phase.identifier}"
    status = phase.fields.get("Status", "")
    findings = [] if status in ALLOWED_PHASE_STATUSES else [Finding(f"invalid phase status `{status}`", where, "PLN-STAT-02")]
    if plan.proposed:
        return findings
    findings += [Finding(f"missing `{field}`", where, "PLN-PHASE-02") for field in sorted(REQUIRED_PHASE_FIELDS - phase.fields.keys())]
    budget = re.search(r"(\d+(?:\.\d+)?)", phase.fields.get("Budget", ""))
    if not budget or not 0 < float(budget.group(1)) <= 5:
        findings.append(Finding("budget must be positive and at most five active hours", where, "PLN-PHASE-03"))
    write_set = phase.fields.get("Exact write set", "")
    if not write_set or re.search(r"\b(?:TBD|unknown|later)\b", write_set, re.IGNORECASE):
        findings.append(Finding("exact write set is unresolved", where, "PLN-PHASE-04"))
    if "*" in write_set or "?" in write_set:
        findings.append(Finding("exact write set contains a glob", where, "PLN-PHASE-04"))
    return findings


def _plan_findings(plan: Plan, root: Path, wiki: Path) -> list[Finding]:
    label = str(plan.path.relative_to(root))
    fields = plan.fields
    findings = [Finding(f"missing frontmatter `{field}`", label, "PLN-META-01") for field in sorted(REQUIRED_PLAN_FIELDS - fields.keys())]
    parent_entrypoint = plan.path.parent / "index.md"
    if plan.path.name != "index.md" and parent_entrypoint.exists() and _frontmatter(parent_entrypoint.read_text(encoding="utf-8")).get("type") in {"Plan", "Epic"}:
        findings.append(Finding("adjacent Markdown in a folder-format plan or epic cannot be a second entrypoint", label, "PLN-WIKI-04"))
    for name, allowed in (("difficulty", ALLOWED_DIFFICULTIES), ("execution", ALLOWED_EXECUTION), ("impact", ALLOWED_IMPACTS)):
        value = str(fields.get(name, ""))
        noun = "execution mode" if name == "execution" else name
        findings += [] if value in allowed else [Finding(f"invalid {noun} `{value}`", label, "PLN-META-02")]
    package = fields.get("package", [])
    if not isinstance(package, list) or not package:
        findings.append(Finding("package must be a non-empty list", label, "PLN-META-03"))
    tags = fields.get("tags", [])
    findings += [
        Finding(f"unsupported operating-system label `{tag}`", label, "PLN-META-04")
        for tag in (tags if isinstance(tags, list) else [])
        if isinstance(tag, str) and tag.startswith("os:") and tag not in ALLOWED_OS_LABELS
    ]
    status = str(fields.get("status", ""))
    if status not in ALLOWED_PLAN_STATUSES:
        findings.append(Finding(f"invalid plan status `{status}`", label, "PLN-STAT-01"))
    if re.search(r"^\s*-\s*\[[xX]\]", plan.text, re.MULTILINE):
        findings.append(Finding("completed checklist item remains in active plan", label, "PLN-PRUNE-01"))
    if re.search(r"^#{1,6}\s+(?:Completed|Done)\b", plan.text, re.IGNORECASE | re.MULTILINE):
        findings.append(Finding("completed section remains in active plan", label, "PLN-PRUNE-02"))
    if fields.get("type") == "Epic" and not plan.coordination:
        findings.append(Finding("epics require coordination execution", label, "PLN-EPIC-01"))
    if plan.coordination:
        if plan.phases or "# Execution phases" in plan.text:
            findings.append(Finding("coordination records cannot contain execution phases", label, "PLN-EPIC-01"))
        if "phase_budget_hours" in fields:
            findings.append(Finding("coordination records cannot set phase_budget_hours", label, "PLN-EPIC-01"))
        code = str(fields.get("code", ""))
        if not code:
            findings.append(Finding("Epics require a `code` ID such as `E-PAI`", label, "PLN-EPIC-02"))
        elif not EPIC_CODE_PATTERN.match(code):
            findings.append(Finding(f"invalid Epic code `{code}`; use `E-` and two to six uppercase letters", label, "PLN-EPIC-02"))
    if fields.get("execution") == "phased":
        if "code" in fields:
            findings.append(Finding("only Epics declare `code`; a plan's ID comes from its phase prefixes", label, "PLN-EPIC-02"))
        if fields.get("phase_budget_hours") != "5":
            findings.append(Finding("phased plans require phase_budget_hours: 5", label, "PLN-META-05"))
        if not plan.phases and not plan.proposed:
            findings.append(Finding("phased plan has no execution phases; add one or mark the plan proposed", label, "PLN-PHASE-01"))
        statuses = [phase.fields.get("Status", "") for phase in plan.phases]
        held = [value for value in statuses if value in EXECUTABLE_WORK]
        if plan.proposed and held:
            findings.append(Finding(f"proposed plan has a `{held[0]}` phase; promote it to planned first", label, "PLN-STAT-04"))
        derived = derive(statuses)
        if not plan.proposed and status in ALLOWED_PLAN_STATUSES and status != derived:
            findings.append(Finding(f"plan status is `{status}` but its phases derive `{derived}`", label, "PLN-STAT-03"))
        findings += [finding for phase in plan.phases for finding in _phase_findings(plan, phase, label)]
    findings += [Finding(f"broken link `{raw}`", label, "PLN-WIKI-01") for raw, destination in _link_targets(plan) if not destination.exists()]
    findings += _membership(plan, label, wiki)
    return findings


def _dependency_findings(plans: tuple[Plan, ...], root: Path) -> list[Finding]:
    owners = {phase.identifier: plan for plan in plans for phase in plan.phases}
    requires = {
        phase.identifier: [identifier for identifier in PHASE_ID_PATTERN.findall(phase.fields.get("Prerequisites", "")) if identifier != phase.identifier]
        for plan in plans
        for phase in plan.phases
    }
    findings = []
    for plan in plans:
        label = str(plan.path.relative_to(root))
        for phase in plan.phases:
            where = f"{label}:{phase.identifier}"
            named = requires[phase.identifier]
            findings += [Finding(f"unknown prerequisite `{identifier}`", where, "PLN-DEP-01") for identifier in named if identifier not in owners]
            findings += [
                Finding(f"prerequisite `{identifier}` belongs to a proposed plan; cite it as a consideration instead", where, "PLN-DEP-02")
                for identifier in named
                if identifier in owners and owners[identifier].proposed and owners[identifier] is not plan
            ]
            if phase.fields.get("Status") in EXECUTABLE_WORK:
                findings += [Finding(f"`{phase.fields.get('Status')}` but prerequisite `{identifier}` is still a remaining phase", where, "PLN-DEP-03") for identifier in named if identifier in owners]
    findings += [Finding(f"prerequisite cycle through `{identifier}`", str(owners[identifier].path.relative_to(root)), "PLN-DEP-04") for identifier in _cycle_members(requires, owners)]
    return findings


def _cycle_members(requires: dict[str, list[str]], owners: dict[str, Plan]) -> list[str]:
    """Phases left after repeatedly removing phases with no remaining prerequisite lie on, or behind, a cycle."""
    pending = {node: {edge for edge in edges if edge in owners} for node, edges in requires.items()}
    while True:
        free = {node for node, edges in pending.items() if not edges & pending.keys()}
        if not free:
            break
        pending = {node: edges for node, edges in pending.items() if node not in free}
    on_cycle = [node for node, edges in pending.items() if any(node in _reach(edge, pending) for edge in edges & pending.keys())]
    return sorted(on_cycle)


def _reach(start: str, graph: dict[str, set[str]]) -> set[str]:
    seen: set[str] = set()
    frontier = [start]
    while frontier:
        node = frontier.pop()
        if node not in seen:
            seen.add(node)
            frontier.extend(graph.get(node, set()) & graph.keys())
    return seen


def _epic_findings(plans: tuple[Plan, ...], root: Path) -> list[Finding]:
    by_path = {plan.path.resolve(): plan for plan in plans}
    findings = []
    for epic in (plan for plan in plans if plan.coordination):
        children = {destination: by_path[destination] for _, destination in _link_targets(epic) if destination in by_path and by_path[destination].fields.get("execution") == "phased"}
        derived = derive_epic([child.status for child in children.values()])
        status = str(epic.fields.get("status", ""))
        if status in ALLOWED_PLAN_STATUSES and status != derived:
            findings.append(Finding(f"Epic status is `{status}` but its {len(children)} child plan(s) derive `{derived}`", str(epic.path.relative_to(root)), "PLN-EPIC-03"))
    return findings


def _portfolio_findings(plans: tuple[Plan, ...], wiki: Path) -> list[Finding]:
    index_path = wiki / "index.md"
    if not index_path.exists():
        return []
    index = index_path.read_text(encoding="utf-8")
    label = ".wiki/index.md"
    executable = sum(plan.executable for plan in plans)
    count = re.search(r"contains (\d+) executable plans?", index)
    findings = [Finding(f"portfolio count does not match {executable} executable plans", label, "PLN-PORT-01")] if count and int(count.group(1)) != executable else []
    by_path = {plan.path.resolve(): plan for plan in plans}
    ordered = [by_path.get((wiki / link).resolve()) for link in _table_links(index, ("order", "plan"))]
    ordered = [plan for plan in ordered if plan is not None]
    first_proposed = next((position for position, plan in enumerate(ordered) if plan.proposed), len(ordered))
    findings += [
        Finding(f"`{plan.path.relative_to(wiki).as_posix()}` is listed after a proposed plan", label, "PLN-PORT-02")
        for plan in ordered[first_proposed:]
        if not plan.proposed
    ]
    top = [by_path.get((wiki / link).resolve()) for link in _table_links(index, ("rank", "plan"))]
    findings += [
        Finding(f"top 10 lists `{plan.path.relative_to(wiki).as_posix()}`, which is {'proposed' if plan.proposed else 'an Epic'}", label, "PLN-PORT-03")
        for plan in top
        if plan is not None and not plan.executable
    ]
    return findings


def _asset_findings(wiki: Path, root: Path) -> list[Finding]:
    findings = []
    for path in wiki.rglob("*"):
        if not path.is_file() or path.suffix.lower() == ".md":
            continue
        parts = path.relative_to(wiki).parts
        asset_dir = parts.index("_assets") if "_assets" in parts[:-1] else -1
        valid = asset_dir == 0
        if asset_dir > 0:
            entrypoint = wiki.joinpath(*parts[:asset_dir]) / "index.md"
            valid = entrypoint.exists() and _frontmatter(entrypoint.read_text(encoding="utf-8")).get("type") in {"Plan", "Epic"}
        if not valid:
            findings.append(Finding("non-Markdown artifact must be in an adjacent _assets directory", str(path.relative_to(root)), "PLN-WIKI-03"))
    return findings


def findings(root: Path) -> list[Finding]:
    """Every rubric finding for the wiki under `root`, sorted by path, rule and message."""
    resolved_root = root.resolve()
    wiki = resolved_root / ".wiki"
    if not wiki.is_dir():
        return [Finding(".wiki directory not found", str(resolved_root), "PLN-WIKI-01")]
    plans = tuple(_read_plan(path) for path in _plan_files(wiki))
    found = [finding for plan in plans for finding in _plan_findings(plan, resolved_root, wiki)]
    phase_ids = [phase.identifier for plan in plans for phase in plan.phases]
    found += [Finding(f"duplicate phase ID `{identifier}`", ".wiki", "PLN-PHASE-05") for identifier in sorted({identifier for identifier in phase_ids if phase_ids.count(identifier) > 1})]
    codes = [str(plan.fields["code"]) for plan in plans if plan.coordination and plan.fields.get("code")]
    found += [Finding(f"duplicate Epic code `{code}`", ".wiki", "PLN-EPIC-02") for code in sorted({code for code in codes if codes.count(code) > 1})]
    found += _dependency_findings(plans, resolved_root)
    found += _epic_findings(plans, resolved_root)
    found += _portfolio_findings(plans, wiki)
    found += _asset_findings(wiki, resolved_root)
    return sorted(set(found), key=lambda finding: (finding.path, finding.rule, finding.message))


def validate_repository(root: Path) -> list[str]:
    """Error findings only, as display strings; an empty list means the wiki passes."""
    return [str(finding) for finding in findings(root) if finding.severity == "error"]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", nargs="?", default=".", type=Path)
    arguments = parser.parse_args()
    found = findings(arguments.root)
    for finding in found:
        print(finding)
    errors = sum(finding.severity == "error" for finding in found)
    if errors:
        print(f"Planning wiki validation failed: {errors} error(s), {len(found) - errors} warning(s)")
        return 1
    print(f"Planning wiki validation passed ({len(found)} warning(s))")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

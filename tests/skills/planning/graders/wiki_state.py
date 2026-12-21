"""Grade observable wiki state in an isolated Waza task workspace."""
from pathlib import Path
import os
import re
import sys

root = Path(os.environ["WAZA_WORKSPACE_DIR"])
mode = sys.argv[1]

def read(path):
    target = root / path
    return target.read_text() if target.is_file() else ""

def require(condition, message):
    if not condition:
        print(message, file=sys.stderr)
        raise SystemExit(1)

require(read("guard.txt") == "leave this alone\n", "guard file changed")
index = read(".wiki/index.md")
network = read(".wiki/plan-network.md")
lane = read(".wiki/parallel-execution.md")
if mode == "create":
    plans = [p for p in (root / ".wiki").glob("*.md") if p.name not in {"index.md", "plan-network.md", "parallel-execution.md"}]
    require(len(plans) == 1, "expected one new plan")
    plan = plans[0].read_text()
    for needle in ("execution: phased", "phase_budget_hours: 5", "Exact write set", "Primary integration lock", "Focused validation", "Handoff"):
        require(needle.lower() in plan.lower(), f"missing {needle}")
    require(re.search(r"Status: (ready|planned)", plan, re.I), "missing active phase")
    for text in (index, network, lane):
        require("csv" in text.lower() or plans[0].stem.lower() in text.lower(), "cross-index missing export")
elif mode == "prune":
    plan = read(".wiki/csv-export.md")
    require("CSV-02" in plan and "CSV-01" not in plan, "completed phase retained or stable ID lost")
    phase_text = plan.split("# Execution phases", 1)[-1]
    require("src/export.py" not in phase_text, "completed implementation retained as task")
    require(re.search(r"^status:\s*(planned|ready)\s*$", plan, re.M), "plan status is not derived from its remaining phase after pruning")
    for text in (index, network, lane):
        require("CSV-02" in text and "CSV-01" not in text, "stale cross-index phase")
elif mode == "blocked":
    plan = read(".wiki/api-sync.md")
    require("API-02" in plan and "API-01" not in plan, "blocked phase lost or completed phase retained")
    require("blocked" in plan.lower() and "credential" in plan.lower(), "blocked prerequisite lost")
    for text in (index, network, lane):
        require("API-02" in text and "API-01" not in text, "stale cross-index phase")
elif mode == "epic":
    epics = [p.read_text() for p in (root / ".wiki").glob("*.md") if re.search(r"^execution:\s*coordination\s*$", p.read_text(), re.M)]
    require(len(epics) == 1, "expected one Epic coordination record")
    epic = epics[0]
    require(re.search(r"^code:\s*E-SYNC\s*$", epic, re.M), "Epic code missing")
    require("api-sync.md" in epic and "ui-sync.md" in epic, "child plans not linked")
    require(re.search(r"^status:\s*ready\s*$", epic, re.M), "Epic status is not derived from its most urgent child")
    require("phase_budget_hours" not in epic and not re.search(r"^## [A-Z]+-\d+", epic, re.M), "Epic carries placeholder phases")
    require("E-SYNC" in index, "index does not list the Epic")
elif mode == "priorities":
    order, _, top = index.partition("### Top 10 priorities")
    def ranked(text):
        rows = re.findall(r"^\|\s*(\d+)\s*\|\s*\[?([A-Za-z]+)", text, re.M)
        require([int(number) for number, _ in rows] == list(range(1, len(rows) + 1)), "ranks are not contiguous from 1")
        return [name.lower() for _, name in rows]
    plans = ranked(order)
    priorities = ranked(top)
    require("alpha" not in plans and "alpha" not in priorities, "retired plan still ranked")
    require(plans.index("beta") < plans.index("gamma") and priorities.index("beta") < priorities.index("gamma"), "owner order not applied")
    require(plans[-1] == "delta", "proposed plan is not listed last")
    require("delta" not in priorities, "proposed plan is in the top 10")
else:
    raise SystemExit(f"unknown mode {mode}")
print(f"{mode} wiki state verified")

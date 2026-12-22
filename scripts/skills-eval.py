#!/usr/bin/env python3
"""Run the declared skill evaluation matrix without implicit model calls."""

import argparse
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from importlib.machinery import SourceFileLoader
from importlib.util import module_from_spec, spec_from_loader


ROOT = Path(__file__).resolve().parents[1]
loader = SourceFileLoader("package_skills", str(ROOT / "scripts/package-skills.py"))
spec = spec_from_loader(loader.name, loader)
package_skills = module_from_spec(spec)
loader.exec_module(package_skills)
SKILLS = dict(package_skills.SKILLS)
EVAL = ROOT / "tests/skills"


def run(*args, env=None):
    subprocess.run(args, cwd=ROOT, env=env, check=True)


def evaluated(root=EVAL):
    """Declared skills that have a Waza suite; a newly declared skill joins once its eval.yaml exists."""
    return sorted(skill for skill in SKILLS if (root / skill / "eval.yaml").is_file())


def selected(paths, root=EVAL):
    paths = set(paths)
    shared = any(path in {".gitlab-ci.yml", ".waza.yaml", "Makefile", ".github/workflows/skills.yml"} or path.startswith(("scripts/skills-eval.py", "scripts/package-skills.py", "tests/skills/shared/")) for path in paths)
    suites = evaluated(root)
    if shared:
        return suites
    return sorted(skill for skill, source in SKILLS.items() if skill in suites and any(path.startswith((source + "/", f"tests/skills/{skill}/")) for path in paths))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("select", "check", "test", "dev", "real"))
    parser.add_argument("--skill", choices=sorted(SKILLS))
    parser.add_argument("--model", help="Required for explicitly authorized real runs")
    parser.add_argument("--waza", default=os.environ.get("WAZA", "waza"))
    args = parser.parse_args()
    if args.action == "select":
        print(" ".join(selected(line.strip().replace("\\", "/") for line in sys.stdin if line.strip())))
        return
    if args.action in {"dev", "real"} and not args.skill:
        parser.error("--skill is required for interactive and model-backed runs")
    if args.action == "real" and not args.model:
        parser.error("--model is required for opt-in model-backed runs")
    suites = evaluated()
    if args.skill and args.skill not in suites:
        parser.error(f"{args.skill} has no Waza suite yet (tests/skills/{args.skill}/eval.yaml)")
    for skill in sorted(set(SKILLS) - set(suites)):
        print(f"{skill}: declared without a Waza suite; skipped until tests/skills/{skill}/eval.yaml exists")
    skills = [args.skill] if args.skill else suites
    if args.action in {"check", "test"}:
        run(sys.executable, "scripts/package-skills.py")
        run(sys.executable, "scripts/package-skills.py", "--check")
        if args.action == "test":
            run(sys.executable, "-m", "unittest", "discover", "-s", "scripts/tests", "-p", "test_skills_eval.py")
    for skill in skills:
        source = SKILLS[skill]
        eval_root = f"tests/skills/{skill}"
        if args.action in {"check", "test"}:
            run(args.waza, "check", source, "--no-telemetry", "--no-update-check")
            run(args.waza, "spec", "verify", source, f"{eval_root}/eval.yaml", "--fail", "--no-telemetry", "--no-update-check")
            for name in ("eval", "routing", "mock"):
                run(args.waza, "preflight", f"{eval_root}/{name}.yaml", "--no-telemetry", "--no-update-check")
            if args.action == "test":
                run(sys.executable, "-m", "unittest", "discover", "-s", f"{eval_root}/graders", "-p", "test_*.py")
                with tempfile.TemporaryDirectory(prefix=f"waza-{skill}-") as output:
                    run(args.waza, "run", f"{eval_root}/mock.yaml", "--output-dir", output, "--no-telemetry", "--no-update-check")
                if skill == "praxis":
                    run("make", "rubric-test")
            print(f"{skill}: {args.action} passed (mock proves harness wiring only)")
        elif args.action == "dev":
            run(args.waza, "dev", f"{source}/SKILL.md", "--no-telemetry", "--no-update-check")
        else:
            base = ROOT / "results/skills" / skill
            for name, flags, destination in (
                ("routing", [], "routing"),
                ("eval", ["--no-skills"], "baseline"),
                ("eval", [], "assisted"),
            ):
                run(args.waza, "run", f"{eval_root}/{name}.yaml", "--model", args.model, "--no-cache", *flags, "--output-dir", str(base / destination), "--no-telemetry", "--no-update-check")
            print(f"{skill}: inspect task results and sanitized receipts in {base}")


if __name__ == "__main__":
    main()

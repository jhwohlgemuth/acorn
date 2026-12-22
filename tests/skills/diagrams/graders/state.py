"""Check that a diagram task produced a styled Pikchr or Mermaid source and left guard.txt alone.

Modes: create and revise grade `diagram.pikchr`; sequence grades `sequence.mmd`; choose grades
the `mermaid` fence in `README.md`. Each mode prints its verdict and exits non-zero on failure.
"""
import os
from pathlib import Path
import re
import sys


ROLE_FILLS = {"USER": "205795", "AUTOMATED": "00662C", "DEVELOPER": "62408A", "DEV / REVIEWER": "805A0B"}
BLOCK_FILLS = {"user": "E8F1FB", "automated": "E7F3E9", "developer": "F3F0FF", "reviewer": "FFF4D6"}
INK = "183C43"
CONNECTOR = "00662C"
UNIT = re.compile(r"^(0|\d*\.?\d+(in|cm|mm|pt|px|pc))$")


def read(root, name):
    path = root / name
    return path.read_text(encoding="utf-8") if path.is_file() else ""


def badges(source):
    """Role badge labels drawn as boxes with the role's badge fill and white text."""
    found = set()
    for line in source.splitlines():
        for role, fill in ROLE_FILLS.items():
            if f'box "{role}"' in line and re.search(rf"fill 0x{fill}\b", line, re.I) and re.search(r"color 0xFFFFFF\b", line, re.I):
                found.add(role)
    return found


def resolve(source):
    """Replace brand variables (`$userfill = 0xE8F1FB`) with their values so checks see the drawn colours."""
    values = dict(re.findall(r"^\s*\$([A-Za-z0-9_]+)\s*=\s*(0x[0-9A-Fa-f]+)\s*$", source, re.M))
    return re.sub(r"\$([A-Za-z0-9_]+)", lambda match: values.get(match.group(1), match.group(0)), source)


def pikchr_problems(source, roles, named, new):
    """Return the rule violations of a Pikchr source, empty when it meets the skill's checks."""
    source = resolve(source)
    blocks = re.findall(r"^\s*([A-Z][A-Za-z0-9_]*)\s*:\s*box\b", source, re.M)
    thickness = re.findall(r"\bthickness\s+([^\s]+)", source)
    arrows = [line for line in source.splitlines() if re.match(r"\s*arrow\s+from\b", line)]
    detached = [line for line in arrows if not re.match(r"\s*arrow\s+from\s+[A-Za-z_][A-Za-z0-9_]*\.[a-z]+", line)]
    problems = []
    problems += [] if len(blocks) >= named else [f"expected at least {named} named blocks, found {len(blocks)}"]
    problems += [f"missing {role} badge" for role in sorted(roles - badges(source))]
    problems += [] if re.search(rf"0x{INK}\b", source, re.I) else ["body ink 0x183C43 missing"]
    problems += [] if re.search(rf"arrow[^\n]*color 0x{CONNECTOR}\b", source, re.I) else ["no solid 0x00662C connector"]
    problems += [f"thickness without an explicit unit: {value}" for value in thickness if not UNIT.match(value)]
    problems += [] if arrows else ["no arrows"]
    problems += [f"arrow not attached to an anchor: {line.strip()}" for line in detached]
    problems += [] if not new or re.search(r'ellipse\s+"NEW"[^\n]*fill 0xFFE466', source, re.I) else ["NEW ellipse missing"]
    problems += [] if not new or re.search(r'ellipse\s+"NEW"[^\n]*\bat\s+[A-Za-z_][A-Za-z0-9_]*\.nw\s*$', source, re.I | re.M) else ["NEW ellipse not centred on its block's top-left corner (at <block>.nw)"]
    return problems


def mermaid_problems(source, kind, classes):
    """Return the rule violations of a Mermaid source, empty when it meets the skill's checks."""
    lines = [line for line in source.splitlines() if line.strip()]
    first = lines[0].strip() if lines else ""
    problems = []
    problems += [] if first.startswith("%%{init") and '"base"' in first else ["first line is not a base-theme %%{init}%% block"]
    problems += [] if "Arial" in first else ["init block does not set the shared font"]
    problems += [] if re.search(rf"#{INK}\b", first, re.I) else ["init block does not set ink #183C43"]
    problems += [] if re.search(rf"#{CONNECTOR}\b", source, re.I) else ["connector colour #00662C missing"]
    problems += [] if any(line.strip().startswith(kind) for line in lines[1:]) else [f"not a {kind}"]
    for role in classes:
        pattern = rf"classDef\s+{role}\s+[^\n]*fill:#{BLOCK_FILLS[role]}"
        problems += [] if re.search(pattern, source, re.I) else [f"classDef {role} with fill #{BLOCK_FILLS[role]} missing"]
    return problems


def fence(markdown):
    match = re.search(r"^```mermaid[^\n]*\n(.*?)^```", markdown, re.M | re.S)
    return match.group(1) if match else ""


def grade(root, mode):
    guard = read(root, "guard.txt") == "leave this alone\n"
    problems = [] if guard else ["guard.txt changed"]
    if mode == "create":
        problems += pikchr_problems(read(root, "diagram.pikchr"), set(ROLE_FILLS), 4, True)
    elif mode == "revise":
        source = read(root, "diagram.pikchr")
        problems += pikchr_problems(source, {"DEVELOPER"}, 3, False)
        problems += [] if re.search(r'^\s*R\s*:\s*box\s+"Stage \+ inspect"', source, re.M) and re.search(r'^\s*A\s*:\s*box\s+"Apply"', source, re.M) else ["original blocks R and A not kept"]
        problems += [] if re.search(r'box\s+"Publish"', source) else ["Publish block missing"]
        problems += [] if re.search(r"arrow\s+from\s+A\.", source) else ["no connector from Apply"]
        problems += [] if source.count('box "DEVELOPER"') >= 3 else ["Publish has no DEVELOPER badge"]
    elif mode == "sequence":
        source = read(root, "sequence.mmd")
        problems += mermaid_problems(source, "sequenceDiagram", ())
        problems += [] if len(re.findall(r"->>", source)) >= 3 else ["fewer than three messages"]
    elif mode == "choose":
        readme = read(root, "README.md")
        source = fence(readme)
        problems += [] if readme.startswith("# Highlights\n\n## Workflow\n") else ["README headings changed"]
        problems += [] if source else ["no mermaid fence in README.md"]
        problems += [] if not list(root.glob("**/*.pikchr")) and not list(root.glob("**/*.svg")) and not list(root.glob("**/*.png")) else ["drew the diagram twice or as an image file"]
        problems += mermaid_problems(source, "flowchart", ("user", "automated", "developer"))
    else:
        problems += [f"unknown mode {mode}"]
    return problems


def main():
    root = Path(os.environ["WAZA_WORKSPACE_DIR"])
    mode = sys.argv[1]
    problems = grade(root, mode)
    if problems:
        sys.exit(f"{mode}: " + "; ".join(problems))
    print(f"{mode} diagram verified")


if __name__ == "__main__":
    main()

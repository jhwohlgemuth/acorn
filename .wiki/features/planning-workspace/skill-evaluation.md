# ACORN skill development and Waza contract

Frozen by PWB-01 on 2026-12-11 as the contract PWB-11 and PWB-13 consume. Later changes must update those phases together.

## Goal

Support rapid, evidence-based improvement of every ACORN-owned skill without making Waza part of the released browser or Desktop runtime. A skill change should have a fast offline check, deterministic artifact/state graders, and an explicit opt-in model-backed comparison path.

The Planning skill provides the first complete example. The ACORN skill receives a smaller initial suite that proves it selects the intended workflow, avoids unrelated file changes, honors trust/review boundaries, and produces the expected research-tool command guidance. Praxis receives code-focused suites proving correct routing, preservation of ACORN-specific rules, no new unsafe/`?`/early-return/unreviewed-output patterns, deterministic sorting, portable feature boundaries, and review-quality findings. Each deterministic Praxis rule candidate must also have a representative pass/fail fixture for its future ast-grep implementation.

## Source and package ownership

Declared skill sources remain in one editable location each:

- ACORN: `crates/acorn-cli/assets/skills/acorn/`;
- Planning: `.agents/skills/planning/`;
- Praxis: `.agents/skills/praxis/`;
- future ACORN-owned skills: a path declared in repository tooling data, not inferred from an arbitrary directory.

Do not copy the Planning or Praxis skill into a second generated source folder. Build output may stage bytes under ignored `target/` or generated asset directories, but editing generated copies is forbidden. The package script verifies that local Markdown links resolve inside the selected skill, excludes caches/secrets/symlinks, and emits a deterministic catalog.

## Repository layout

```text
.waza.yaml
skills/
  catalog.json              # generated or committed only if the selected contract requires it
evals/
  skills/
    acorn/
      eval.yaml
      routing.yaml
      mock.yaml
      tasks/
      graders/
    praxis/
      eval.yaml
      routing.yaml
      mock.yaml
      tasks/
      graders/
    planning/
      eval.yaml
      routing.yaml
      mock.yaml
      tasks/
      graders/
  shared/
    graders/
    fixtures/
results/
  skills/
    <skill>/
      baseline/
      assisted/
      routing/
```

Names are illustrative. PWB-11 froze the packaged split (`scripts/package-skills.py`: tracked and untracked, non-ignored skill files) and PWB-13 freezes the eval tracked/generated split and ignores volatile model result payloads unless an explicit sanitized result is part of review evidence. The declared matrix includes `acorn`, `planning`, and `praxis`; the later ast-grep rule package is validated beside Praxis but is not itself presented as another skill.

## Waza workflow

### Offline required gates

For each declared skill:

1. `waza check <skill-root>`;
2. `waza spec verify <skill-root> <evals>/eval.yaml --fail`;
3. `waza preflight` for evaluation and routing specs;
4. deterministic grader unit tests;
5. mock harness run that proves task injection, workspace isolation, grader invocation, and cleanup without a model call; and
6. skill package/path/link/hash validation.

Repository targets should provide:

- `make skills-check` — all declared skills, no model calls;
- `make skill-check SKILL=<name>` — one skill, no model calls;
- `make rubric-test` — the pinned ast-grep rule, fixture and catalog-linkage checks for Praxis (implemented);
- `make skills-test` — checks plus grader tests, mock runs and declared rule suites;
- `make skill-test SKILL=<name>` — one skill full offline path;
- `make skills-dev SKILL=<name>` — interactive Waza development for one skill; and
- `make skill-test-real SKILL=<name>` — explicit model-backed opt-in, paired baseline and skill-assisted runs.

If a future Waza CLI changes syntax, the plan records a bounded qualification phase instead of maintaining undocumented shell wrappers around unstable behavior.

### Model-backed opt-in

Model-backed runs are opt-in because they cost tokens and may contact configured providers. They must:

- pin or record the model/executor;
- run the same task set with and without the skill;
- use `--no-cache` for baseline comparison evidence;
- avoid credentials and private repository content;
- report thresholds and trial count;
- separate routing/activation failures from artifact-quality failures;
- retain sanitized run summaries and grader output; and
- never turn a failed external run into a source-gate failure when the offline suite passed, unless policy intentionally changes.

The current OKF Planning eval is the import basis:

- create a bounded plan;
- prune completed work;
- preserve blocked work;
- resume a bounded implementation;
- write/resume a source-backed draft;
- review claims with verified/incorrect/unresolved verdicts; and
- reject unrelated requests without modifying unrelated state.

ACORN skill tasks should be selected from the public ACORN workflow contract and focus on observable behavior rather than prose style, for example correct tool/command selection, missing-evidence refusal, no unrelated edits, review-before-application, and deterministic validation/acceptance.

Praxis tasks must distinguish skill judgment from deterministic enforcement. Grade source/test outcomes for surgical Rust changes, correct ACORN module/fixture selection, safe errors, no forbidden constructs, portable feature gating, trust-boundary handling, and concrete prioritized reviews. Separately test every proposed ast-grep rule candidate against positive, negative, autofix, ambiguity, unsupported-syntax, and legacy-baseline fixtures. Rules that depend on “new code,” authorship, or intent remain changed-lines/report-only until that boundary is proven; do not claim a prose rule is machine-enforced merely because it has a candidate ID.

## Grader design

Prefer artifact/state graders over lexical prose graders:

- inspect exact source files changed;
- run focused tests already present in the task workspace;
- assert required plan phase fields/IDs, stable index/network/lane changes, and preserved unrelated sections;
- assert a model did not alter guard files, credentials, generated content, or unrelated packages;
- separate syntax/contract validity from task goal completion;
- include readable failure reasons naming the missing or incorrect state; and
- run with bounded CPU/time and no network unless a named task explicitly qualifies a fake/local server.

Every grader gets unit tests with known pass/fail fixtures. Graders themselves are reviewable code and obey repository Python/Rust security and style requirements.

## CI strategy

### Pull requests

- Detect changed skill source, references, scripts, eval specs, graders and root Waza configuration.
- Run only impacted offline skill suites plus shared grader/package checks for normal pull requests.
- Run all declared skill offline suites when shared tooling, package schema, runtime/package script, or global config changes.
- Publish a compact matrix summary with skill, task count, result and artifact paths.

### Scheduled/manual

- Pin the Waza binary and verify its checksum.
- Run the complete offline suite on a schedule.
- Expose model-backed evaluation as a manual/authorized workflow requiring a named skill, model, task subset, and protected secret environment.
- Do not print access tokens, full prompts, or sensitive workspace contents into logs.

## Release integration

Skill packaging and Waza outcomes have separate roles:

- packaging proves the skill and associated rule bytes are complete, deterministic, bounded and hash-matched;
- ast-grep fixtures prove deterministic structural rules behave as declared, without claiming prose judgment is machine-enforced;
- offline Waza proves the declared skills and eval harness are structurally runnable;
- model-backed Waza provides quality evidence for a named model/task version; and
- browser/Desktop acceptance proves users can inspect and download the selected bundle.

A release manifest records the skill catalog/hash and package revision. Browser and Desktop bundles reject mismatched skill archives. Release installation does not silently overwrite user-exported skill directories.

## Human development loop

For a skill change:

1. edit only the canonical skill source;
2. update/extend a focused eval task or grader when behavior changes;
3. run `skill-check` and `skill-test` offline;
4. run `skills-dev` for interactive inspection when desired;
5. optionally run the named model-backed comparison and inspect the baseline delta;
6. rebuild the Skills catalog and verify the new archive manifest;
7. inspect the Skills page in browser and, for release changes, native Save; and
8. record the Waza/tool version, task/spec version, thresholds, and remaining uncertainty in the change or release evidence.

This loop supports ACORN, Planning, and Praxis first, but the selection is data-driven so later ACORN-owned skills do not require a new Make target, route, or CI job structure. The same declaration can later attach ast-grep configuration and rule suites to Praxis without publishing the rules as another skill tab.

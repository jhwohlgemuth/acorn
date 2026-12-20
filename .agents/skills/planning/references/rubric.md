# Planning rubric

Rubric version: **1** (2026-12-20). Bump the version when a rule ID, check or severity changes; never reuse a retired ID.

Every checkable planning rule has one stable `PLN-*` ID, mirroring the Praxis `PRX-*` catalog. `scripts/validate_wiki.py` enforces them and prints each finding as `path: severity[PLN-…] message`. `error` findings fail the run; `warning` findings are reported only, because their evidence is prose (a prerequisite field may mention a phase without depending on it). **State machine** names the invariant or rule in [states.md](states.md) that the check enforces.

ast-grep has no Markdown grammar, so these rules are Python checks rather than ast-grep YAML. They keep the Praxis layout: one catalog row per rule, and per-rule test cases in `tests/cases/<ID>.md` with at least one `valid` and one `invalid` case each.

## Running the rubric

```bash
python3 <planning-skill>/scripts/validate_wiki.py <repository-root>   # findings; errors fail
python3 -m unittest discover -s <planning-skill>/scripts -p 'test_*.py'  # rule cases, catalog linkage, validator tests
python3 <planning-skill>/scripts/state_machine.py                       # exhaustive model check of states.md
```

`test_rubric.py` checks that the base wiki in `tests/base/wiki/` has no findings, that every rule in the validator's `RULES` table has exactly one catalog row with the same severity, and that each rule's valid cases stay silent while its invalid cases fire. Case files edit a copy of the base wiki; their format is documented at the top of `test_rubric.py`. Never weaken a rule or edit its cases to make a wiki pass: fix the wiki.

## Status

| ID | Rule | Severity | State machine | Cases |
| --- | --- | --- | --- | --- |
| PLN-STAT-01 | A plan status is one of the plan statuses | error | W1 | [PLN-STAT-01](../tests/cases/PLN-STAT-01.md) |
| PLN-STAT-02 | A phase status is one of the phase statuses; `proposed` is a plan status only | error | W1 | [PLN-STAT-02](../tests/cases/PLN-STAT-02.md) |
| PLN-STAT-03 | A plan's status equals the status derived from its phases | error | W2 | [PLN-STAT-03](../tests/cases/PLN-STAT-03.md) |
| PLN-STAT-04 | A proposed plan has no ready, in-progress or waiting phase | error | W3 | [PLN-STAT-04](../tests/cases/PLN-STAT-04.md) |

## Phases

| ID | Rule | Severity | State machine | Cases |
| --- | --- | --- | --- | --- |
| PLN-PHASE-01 | A phased plan that is not proposed has at least one phase | error | W4 | [PLN-PHASE-01](../tests/cases/PLN-PHASE-01.md) |
| PLN-PHASE-02 | A phase of a plan that is not proposed has every required field | error | W4 | [PLN-PHASE-02](../tests/cases/PLN-PHASE-02.md) |
| PLN-PHASE-03 | A phase budget is positive and at most five active hours | error | W4 | [PLN-PHASE-03](../tests/cases/PLN-PHASE-03.md) |
| PLN-PHASE-04 | An exact write set is resolved and has no glob | error | W4 | [PLN-PHASE-04](../tests/cases/PLN-PHASE-04.md) |
| PLN-PHASE-05 | Phase IDs are unique across the wiki | error | W8 | [PLN-PHASE-05](../tests/cases/PLN-PHASE-05.md) |

## Dependencies

| ID | Rule | Severity | State machine | Cases |
| --- | --- | --- | --- | --- |
| PLN-DEP-01 | A prerequisite phase ID names an existing phase | error | W6 | [PLN-DEP-01](../tests/cases/PLN-DEP-01.md) |
| PLN-DEP-02 | A prerequisite never names a phase of a proposed plan | error | W7 | [PLN-DEP-02](../tests/cases/PLN-DEP-02.md) |
| PLN-DEP-03 | A ready, in-progress or waiting phase names no remaining phase as a prerequisite | warning | W5 | [PLN-DEP-03](../tests/cases/PLN-DEP-03.md) |
| PLN-DEP-04 | Phase prerequisites are acyclic | warning | W6 | [PLN-DEP-04](../tests/cases/PLN-DEP-04.md) |

## Epics

| ID | Rule | Severity | State machine | Cases |
| --- | --- | --- | --- | --- |
| PLN-EPIC-01 | An Epic uses coordination execution and has no phases or phase budget | error | E4 | [PLN-EPIC-01](../tests/cases/PLN-EPIC-01.md) |
| PLN-EPIC-02 | An Epic has a unique `code` of `E-` and two to six uppercase letters; executable plans have none | error | E4 | [PLN-EPIC-02](../tests/cases/PLN-EPIC-02.md) |
| PLN-EPIC-03 | An Epic's status is derived from its executable child plans | error | E0 | [PLN-EPIC-03](../tests/cases/PLN-EPIC-03.md) |

## Portfolio

| ID | Rule | Severity | State machine | Cases |
| --- | --- | --- | --- | --- |
| PLN-PORT-01 | The portfolio count matches executable plans that are not proposed | error | P3 | [PLN-PORT-01](../tests/cases/PLN-PORT-01.md) |
| PLN-PORT-02 | Proposed plans follow every other plan in the Order table | error | P1 | [PLN-PORT-02](../tests/cases/PLN-PORT-02.md) |
| PLN-PORT-03 | The top 10 table lists no proposed plan or Epic | error | P2 | [PLN-PORT-03](../tests/cases/PLN-PORT-03.md) |

## Metadata

| ID | Rule | Severity | State machine | Cases |
| --- | --- | --- | --- | --- |
| PLN-META-01 | Required front matter is present | error | — | [PLN-META-01](../tests/cases/PLN-META-01.md) |
| PLN-META-02 | Difficulty, impact and execution use allowed values | error | — | [PLN-META-02](../tests/cases/PLN-META-02.md) |
| PLN-META-03 | `package` is a non-empty list | error | — | [PLN-META-03](../tests/cases/PLN-META-03.md) |
| PLN-META-04 | Operating-system tags use canonical `os:` labels | error | — | [PLN-META-04](../tests/cases/PLN-META-04.md) |
| PLN-META-05 | Phased plans set `phase_budget_hours: 5` | error | — | [PLN-META-05](../tests/cases/PLN-META-05.md) |

## Pruning

| ID | Rule | Severity | State machine | Cases |
| --- | --- | --- | --- | --- |
| PLN-PRUNE-01 | No checked checklist items remain | error | — | [PLN-PRUNE-01](../tests/cases/PLN-PRUNE-01.md) |
| PLN-PRUNE-02 | No Completed or Done sections remain | error | — | [PLN-PRUNE-02](../tests/cases/PLN-PRUNE-02.md) |

## Wiki structure

| ID | Rule | Severity | State machine | Cases |
| --- | --- | --- | --- | --- |
| PLN-WIKI-01 | Internal links resolve | error | — | [PLN-WIKI-01](../tests/cases/PLN-WIKI-01.md) |
| PLN-WIKI-02 | A plan is listed in its nearest index and in every portfolio guide | error | — | [PLN-WIKI-02](../tests/cases/PLN-WIKI-02.md) |
| PLN-WIKI-03 | Non-Markdown artifacts live in an adjacent `_assets` directory | error | — | [PLN-WIKI-03](../tests/cases/PLN-WIKI-03.md) |
| PLN-WIKI-04 | A folder-format plan has one entrypoint | error | — | [PLN-WIKI-04](../tests/cases/PLN-WIKI-04.md) |

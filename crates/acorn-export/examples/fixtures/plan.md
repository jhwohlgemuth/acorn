---
title: Share measurements between sites HOSTILE
description: Sites exchange checked measurements every night.
created: "2026-01-05"
updated: "2026-01-09"
impact: high
status: ready
execution: phased
phase_budget_hours: 5
---

# Outcome

Each site sends its **checked** measurements to the others every night. See [the site](https://acorn.ornl.gov) and [a plan](epic.md). HOSTILE

1. Collect
   - Read the instruments
   - Mark gaps
2. Check
3. Send

```pikchr
box "Collect"; arrow; box "Send"
```

# Risks and mitigations

| Risk | Response |
| --- | --- |
| A site is offline | Send again the next night and list the missing site in the morning report |
| Clocks differ | Use UTC everywhere HOSTILE |

# Acceptance criteria

- Every site has the same measurements by 06:00 UTC.
- A failed transfer names the site, the file and the reason.

# Execution phases

## MSR-01 — Collect measurements

- Status: ready
- Outcome: A nightly job writes one file per instrument.
- Prerequisites: none

## MSR-02 — Send measurements

- Status: blocked
- Outcome: Files reach every site.
- Prerequisites: MSR-01 and a firewall rule HOSTILE

## MSR-03 — Report gaps

- Status: planned
- Budget: 2.5 hours

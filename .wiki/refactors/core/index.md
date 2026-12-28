# Core Refactor Plans

## In Progress

- [Remote create container targets](remote-create-container-targets.md) - Add preflight, rollback, cleanup, and live validation for remote container creation.

## Planned

- [CLI composition boundary](cli-composition-boundary.md) - Normalize parser values, isolate startup, share remote serve dispatch, and map reports/exits once.
- [Simplify the RADS schema fields](rads-schema-fields.md) - Accept plain text or detail in each field, and replace overlapping fields outright, with no support for old names. RSF-24 and RSF-25 are ready.
- [Structured research-activity enrichment](research-activity-enrichment-integration.md) - Map provider and logbook evidence into the typed activity fields with deterministic merge behavior. ENR-01 is ready.

# Independent ModelPack producer preparation

Preparation verified November 28, 2026; MOD-09 acceptance remains open.

The producer pin is modctl v0.2.2, source commit
`441e8482460ff53fa8ed4c00132211b7feb3a370`. Its annotated tag explicitly
identifies this as a compatibility build emitting legacy `vnd.cnai.*` and
`org.cnai.*` identifiers. Do not label its output as evidence for newer
wire-format identifiers without a separate producer pin.

Sources inspected:

- [Pinned producer source](https://github.com/modelpack/modctl/tree/441e8482460ff53fa8ed4c00132211b7feb3a370)
- [Annotated tag](https://api.github.com/repos/modelpack/modctl/git/tags/64586b51cf5e9383f01db8387627a74afa0ebcc3)
- [Release checksums](https://github.com/modelpack/modctl/releases/download/v0.2.2/checksums.txt)
- [Pinned build instructions](https://github.com/modelpack/modctl/blob/v0.2.2/docs/getting-started.md)

The Darwin ARM64 archive was downloaded and SHA-256 verified against the
published checksum. The executable reports version v0.2.2 and commit 441e848.
`build --help` confirms `--raw` (default true), `--no-creation-time`, and explicit
`--storage-dir`/`--log-dir`. Use isolated directories and no remote output when
producing fixtures. Use `--no-creation-time` for reproducibility.

`manifest.json` records producer provenance only. Its empty artifact list is
intentional: no model fixture has been produced, decoded, or materialized by
ACORN yet. Remaining MOD-09 work is to produce raw and archived fixtures,
record each content digest and expected normalized inventory after MOD-07,
and verify offline decoding, planning, and materialization. ModelKit needs a
separate producer pin; modctl is a ModelPack producer.

# Vendored diagram renderers

Copies of the browser workspace's renderers in `crates/acorn-web/assets/`, so CLI presentations draw the same diagrams. `crates/acorn-web/assets/NOTICE.md` records their sources, versions and hashes. Change them there, then copy them here; a test compares both.

- `mermaid/`: Mermaid 11.6.0, MIT license, `mermaid/LICENSE`.
- `pikchr/`: Pikchr, zero-clause BSD license, `pikchr/LICENSE`.

`../diagram.js` is ACORN's own drawing step. It is copied from the browser workspace and compared the same way.

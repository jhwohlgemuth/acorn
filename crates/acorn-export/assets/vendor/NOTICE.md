# Diagram renderers

`../diagram.js` draws diagrams with these files. The `acorn` command compiles them in, and `crates/acorn-web/build.rs` copies them for the browser workspace, so both give the same drawings. `revealjs/NOTICE.md` covers the presentation files.

## Pikchr

`pikchr/pikchr.wasm` and `pikchr/pikchr.js` are unchanged copies of `extsrc/pikchr.wasm` and `extsrc/pikchr.js` from the Fossil trunk (https://fossil-scm.org/home/raw/extsrc/pikchr.wasm?ci=trunk and https://fossil-scm.org/home/raw/extsrc/pikchr.js?ci=trunk), retrieved December 14, 2026. They are Pikchr compiled to WebAssembly with Emscripten, plus Emscripten's generated loader. The loader names a cache-busting `pikchr-v<n>.wasm`, so `../diagram.js` fetches `pikchr.wasm` itself and passes it as `wasmBinary`. SHA-256: `60ea982af992359ddfac4250083e932bb8fbb366fae0fbe72feea7490ffee7ef` (pikchr.wasm), `b28010da3e48a3cc4e4339fc16354cc434e136eaa221b879fbd7bf0feb7a415c` (pikchr.js). Pikchr is released under the zero-clause BSD license, reproduced in `pikchr/LICENSE`.

## Mermaid

`mermaid/mermaid.min.js` is an unchanged copy of `docs/mermaid.min.js`, the Mermaid 11.6.0 browser build that `mdbook-mermaid` 0.17.0 installs for the book (`mermaid.version` reports `11.6.0`). It was not compared byte for byte with the npm `mermaid@11.6.0` package. `../diagram.js` loads it only when a Mermaid diagram is drawn and renders in Mermaid's `strict` security level. SHA-256 of the file as stored in git, with LF line endings: `eefea253bed9655e838eb874ff955c46872f982a8e26290c1dd2982ddc0a4703`. Mermaid is released under the MIT license, reproduced in `mermaid/LICENSE`; its bundled dependencies keep their own license comments inside the file.

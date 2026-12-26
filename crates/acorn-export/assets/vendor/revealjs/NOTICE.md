# RevealJS

Unchanged copies from the `reveal.js` 6.0.2 npm package (https://www.npmjs.com/package/reveal.js/v/6.0.2), retrieved December 22, 2026. The package archive matched the SHA-512 integrity value npm publishes. RevealJS is released under the MIT license, reproduced in `LICENSE` and in every deck.

| File | Package path | SHA-256 |
| --- | --- | --- |
| `highlight.js` | `dist/plugin/highlight.js` | `6c98ab2d30c913516efed604909ad525367ad5d7ba1715f43d3b2f662a31d6a8` |
| `LICENSE` | `LICENSE` | `b2883e4b610bfa1b4d8fff84c4d4b825cc7d553cbd9fec4777c04068a2859dc0` |
| `markdown.js` | `dist/plugin/markdown.js` | `7a8991997115b882b5f7813a903ed74bf17ab0bbdb90569d5f4331680af92ad9` |
| `notes.js` | `dist/plugin/notes.js` | `447c42f365876e41853de81453d0c53c580c5b2099132e8f61200de4a0ba2af3` |
| `reset.css` | `dist/reset.css` | `39413c3490fdcf826427c26ff4c1ee59ea961a0aa8507c18454e0c6dc96c12d8` |
| `reveal.css` | `dist/reveal.css` | `615ee850cbbb98a0f688b60ed37b21819a3f54c9f3e6f20e33e63693ab74a0c0` |
| `reveal.js` | `dist/reveal.js` | `aa1bbbf2617b23a623b23612cb3c5bdb63de512e652bf20fcfa832b045d37844` |
| `search.js` | `dist/plugin/search.js` | `887591079bebb965a8d07300b323339ed98d9f4504987713379174f2480d2eb0` |
| `zoom.js` | `dist/plugin/zoom.js` | `ff65816a86a2c0e2d52250d41e4be296b4198fd7684359b4f92a9be5a29ccea8` |

The highlight and Markdown plugins contain highlight.js 11.11.1 (BSD-3-Clause) and marked (MIT). RevealJS's own math plugin loads KaTeX from a network, so `assets/scripts/math.js` replaces it with these files from the `katex` 0.19.1 npm package (https://www.npmjs.com/package/katex/v/0.19.1), retrieved December 24, 2026 and released under the MIT license:

| File | Package path | SHA-256 |
| --- | --- | --- |
| `katex.css` | `dist/katex.min.css`, with its WOFF2 fonts put in as data URLs and the other font formats removed | `c8154259fb268d0e8d3e32fe2bc86ad3f9b8ffa696623012dedf7363d039f96c` |
| `katex.js` | `dist/katex.min.js`, unchanged | `fa140498b8cfc8302cbe5e7cb1bdbc1f952bc38b3fa258ede09e73edbf9a74bc` |

These plugins by other authors come from the npm packages named here, retrieved December 24, 2026. All use the MIT license. The files are unchanged, except that a carriage return in some of them is a line feed, because a browser reads it as one before it checks a script's hash.

| File | Package | Package path | SHA-256 |
| --- | --- | --- | --- |
| `copycode.css` | `reveal.js-copycode` 1.4.2 | `plugin/copycode/copycode.css` | `ed8f4f389c1fcbf7cec968b0d963e97e365ccf840359c85fb7ccc62e2ec3739e` |
| `copycode.js` | `reveal.js-copycode` 1.4.2 | `plugin/copycode/copycode.js` | `f4d6d2f8629c1432bd40b406db9efe40adac621f3fe5aeebf6db78219e1fdeba` |
| `menu.css` | `reveal.js-menu` 2.1.0 | `menu.css` | `d1f53c1ca2da4e38337da57d0a04aa6ec37c8a5037ce8eb32b533aae58142ddf` |
| `menu.js` | `reveal.js-menu` 2.1.0 | `menu.js` | `975e1d92515c5b99966abeb0ffd29a5b47d655eadfde662bed6b74fab5f31400` |
| `pointer.css` | `reveal.js-pointer` 0.1.4 | `dist/pointer.css` | `5010c41fd84c17e8b254cdada1ffb7937fdbddb0021c27b130d87f8a9900ad2b` |
| `pointer.js` | `reveal.js-pointer` 0.1.4 | `dist/pointer.js` | `f4628f1ffeb0c2ae5edb59b97f12c6a892183ccf5ae5eb7a92069ea5e8be7869` |
| `verticator.css` | `reveal.js-verticator` 1.3.5 | `plugin/verticator/verticator.css` | `8eb45308ac16a638b6b91a5c4a05b91fc0b5f79209eb1920491a2dfd52f0c94e` |
| `verticator.js` | `reveal.js-verticator` 1.3.5 | `plugin/verticator/verticator.js` | `bd4aa3a8628dfa21dc33ca29da3ef11834a45545e5be60285715e26e213ad299` |

These plugins were retrieved December 25, 2026, also under the MIT license. The two npm archives matched the SHA-512 integrity values npm publishes.

| File | Source | Path | SHA-256 |
| --- | --- | --- | --- |
| `simplemenu.css` | `reveal.js-simplemenu` 2.2.0 on npm | `plugin/simplemenu/simplemenu.css` | `0057566266fc2350f23ab6218b5f74d58ee14c36d32b4bcbf329ef04495c6201` |
| `simplemenu.js` | `reveal.js-simplemenu` 2.2.0 on npm | `plugin/simplemenu/simplemenu.js` | `198a57872bd690be1adf8598a34d364598a39753bc8eafabef92b6420e62f9f6` |
| `tablechart.css` | `reveal.js-tablechart` 2.0.9 on npm | `plugin/tablechart/tablechart.css` | `ba8237558df6f06fa6be9b3945b232ef15c04d655e0362fc82a11ebad9d36443` |
| `tablechart.js` | `reveal.js-tablechart` 2.0.9 on npm | `plugin/tablechart/tablechart.js` | `2b6e11271f5b257da1dd9ad3fa7e6e42e396ac67faa315e29d31568d7dbec42b` |
| `glossary.js` | [reveal.js-glossary](https://github.com/florianloyns/reveal.js-glossary) 1.3.1, commit `d076b74002f8770d356dbdcad2a5cc0f056d26f8` | `plugin/glossary/glossary.js` | `7ad7ff3c1ce730d7a1b90ec367770eaaccfd8d98fc5abfeb3536a8b5c55164c1` |
| `sequence.js` | [reveal.js-sequence](https://github.com/florianloyns/reveal.js-sequence) 1.1.2, commit `578244894486d7af55fe717815c92bfbba0b4e10` | `plugin/sequence/sequence.js`, changed as below | `38d5510aeda79ea0603db5c95321c20223013fad5f6a4935936527a7a66c6d41` |

`sequence.js` has German labels for screen readers. ACORN's copy says `Step` instead of `Schritt` and `Show why` instead of `Begründung anzeigen`, uses the plain text of a step's title in the label, and takes a step's number from `data-number`, so a sequence that continues on another slide keeps counting. The other files are unchanged, except for carriage returns as above. References are shown by ACORN's own `assets/scripts/references.js`.

`PLUGIN-LICENSES` (`626c53d25b2eb2366960a74f7102e916f01bcd33b97c7d5e85a337675202526c`) holds the licenses of highlight.js, KaTeX, marked and all of these plugins. A deck that uses one of them includes it.

`src/deck/reveal/mod.rs` pins the same values and refuses other files. To update, replace the files, these values and the pinned ones together, then run `make deck-test`; the speaker window's script hash changes when `notes.js` does.

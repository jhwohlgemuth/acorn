# RevealJS

Unchanged copies from the `reveal.js` 6.0.2 npm package (https://www.npmjs.com/package/reveal.js/v/6.0.2), retrieved December 22, 2026. The package archive matched the SHA-512 integrity value npm publishes. RevealJS is released under the MIT license, reproduced in `LICENSE` and in every deck.

| File | Package path | SHA-256 |
| --- | --- | --- |
| `LICENSE` | `LICENSE` | `b2883e4b610bfa1b4d8fff84c4d4b825cc7d553cbd9fec4777c04068a2859dc0` |
| `notes.js` | `dist/plugin/notes.js` | `447c42f365876e41853de81453d0c53c580c5b2099132e8f61200de4a0ba2af3` |
| `reset.css` | `dist/reset.css` | `39413c3490fdcf826427c26ff4c1ee59ea961a0aa8507c18454e0c6dc96c12d8` |
| `reveal.css` | `dist/reveal.css` | `615ee850cbbb98a0f688b60ed37b21819a3f54c9f3e6f20e33e63693ab74a0c0` |
| `reveal.js` | `dist/reveal.js` | `aa1bbbf2617b23a623b23612cb3c5bdb63de512e652bf20fcfa832b045d37844` |

`src/deck/reveal/mod.rs` pins the same values and refuses other files. To update, replace the files, these values and the pinned ones together, then run `make deck-test`; the speaker window's script hash changes when `notes.js` does.

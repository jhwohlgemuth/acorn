// SPDX-License-Identifier: MIT
// Typeset formulas with the KaTeX in this file. The Math plugin of RevealJS does the same with files it fetches from a
// server, which a presentation that works without a network cannot.
window.RevealKatex = () => ({
    id: "katex",
    init: () => {
        document.querySelectorAll(".reveal .math").forEach((node) => {
            katex.render(node.textContent, node, { displayMode: node.classList.contains("display"), strict: "ignore", throwOnError: false });
        });
    },
});

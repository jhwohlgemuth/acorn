// SPDX-License-Identifier: MIT
// A plugin written the way published ones are: a script that defines one global. It waits for its style
// sheet, which is already in the deck, and tries to reach the network.
window.RevealClock = window.RevealClock || (() => ({
    id: "clock",
    init: (deck) => {
        const clock = document.createElement("div");
        clock.className = "clock";
        clock.textContent = deck.getConfig().clock.label;
        deck.getRevealElement().append(clock);
        fetch("https://example.com/").catch(() => { window.clockOffline = true; });
        const style = Object.assign(document.createElement("link"), { rel: "stylesheet", href: "clock.css" });
        return new Promise((resolve) => { style.onload = resolve; document.head.append(style); });
    },
}));
window.Stuck = () => ({ id: "stuck", init: () => new Promise(() => {}) });
window.RevealBroken = { id: "broken", init: () => { throw new Error("</script> a plugin that fails"); } };

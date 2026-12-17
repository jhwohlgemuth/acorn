function escapeCode(text) {
    return text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
}
function highlightCode(Prism, text, language) {
    const aliases = { "json-ld": "json", jsonc: "javascript", cff: "yaml", "rdf-xml": "markup", xml: "markup", zon: "zig", text: "markdown" };
    const selected = aliases[language] || language;
    // Structured grammars tokenize long string lines linearly, so formatted metadata with long prose fields stays highlighted.
    const structured = ["diff", "javascript", "json", "turtle", "yaml", "zig"].includes(selected);
    const detected = selected === "auto" ? (/^\s*[[{]/.test(text) ? "json" : /^\s*</.test(text) ? "markup" : "markdown") : selected;
    // Bound synchronous grammar work. Markdown's inline patterns can match across lines and grow
    // super-linearly with block size, so Markdown is tokenized one bounded block at a time.
    const bounded = text.length > (structured ? 131_072 : detected === "markdown" ? 32_768 : 16_384);
    if (bounded) return escapeCode(text);
    const grammar = Prism.languages[detected] || Prism.languages.markdown;
    if (grammar !== Prism.languages.markdown) return Prism.highlight(text, grammar, detected);
    return markdownBlocks(text).map((block) => (block.length > 2_048 ? escapeCode(block) : Prism.highlight(block, grammar, "markdown"))).join("");
}
// Splits Markdown after blank lines, keeping front matter and fenced code whole, so the blocks join back to the text.
function markdownBlocks(text) {
    const blocks = [];
    let start = 0;
    let fence = "";
    for (const match of text.matchAll(/[^\r\n]*(?:\r\n|[\r\n]|$)/g)) {
        if (match[0] === "") break;
        const line = match[0].replace(/[\r\n]+$/, "");
        const marker = /^ {0,3}(`{3,}|~{3,})/.exec(line)?.[1] || "";
        const end = match.index + match[0].length;
        if (match.index === 0 && line.trimEnd() === "---") fence = "---";
        else if (fence === "---") fence = line.trimEnd() === "---" ? "" : fence;
        else if (fence) fence = marker[0] === fence[0] && marker.length >= fence.length && line.trim() === marker ? "" : fence;
        else if (marker) fence = marker;
        else if (line.trim() === "") { blocks.push(text.slice(start, end)); start = end; }
    }
    if (start < text.length) blocks.push(text.slice(start));
    return blocks;
}
function lineStarts(text) {
    return [0, ...Array.from(text.matchAll(/\r\n|[\r\n]/g), (match) => match.index + match[0].length).filter((offset) => offset < text.length)];
}
function lowerBound(length, before) {
    let low = 0;
    let high = length;
    while (low < high) {
        const middle = Math.floor((low + high) / 2);
        if (before(middle)) low = middle + 1;
        else high = middle;
    }
    return low;
}
function observeLineNumbers() {
    const hosts = new Map();
    const selector = ".code-viewport";
    function attach(host) {
        if (hosts.has(host)) return;
        const pre = host.querySelector("pre");
        const gutter = host.querySelector(".line-numbers");
        if (!pre || !gutter) return;
        let dirty = true;
        let frame = 0;
        let starts = [];
        let nodes = [];
        function render() {
            frame = 0;
            if (!pre.clientHeight || !host.isConnected) return;
            if (dirty) {
                starts = lineStarts(pre.textContent);
                nodes = [];
                const walker = document.createTreeWalker(pre, NodeFilter.SHOW_TEXT);
                let end = 0;
                while (walker.nextNode()) {
                    const node = walker.currentNode;
                    end += node.length;
                    if (node.length) nodes.push({ node, end });
                }
                dirty = false;
            }
            const bounds = pre.getBoundingClientRect();
            const origin = gutter.getBoundingClientRect().top;
            const style = getComputedStyle(pre);
            const height = parseFloat(style.lineHeight);
            const range = document.createRange();
            function top(index) {
                const offset = starts[index];
                const part = nodes[lowerBound(nodes.length, (index) => nodes[index].end <= offset)];
                if (!part) return bounds.top + pre.clientTop + parseFloat(style.paddingTop) - pre.scrollTop;
                const position = offset - (part.end - part.node.length);
                range.setStart(part.node, position);
                range.setEnd(part.node, position + 1);
                const rect = range.getBoundingClientRect();
                return rect.top - (height - rect.height) / 2;
            }
            // Measure only visible logical lines; wrapped continuations keep the same number.
            const first = lowerBound(starts.length, (index) => top(index) + height < bounds.top);
            const visible = document.createDocumentFragment();
            const bottom = bounds.top + pre.clientTop + pre.clientHeight;
            const limit = Math.ceil(pre.clientHeight / height) + 2;
            for (let index = first; index < starts.length && index < first + limit; index += 1) {
                const y = top(index);
                if (y >= bottom) break;
                const number = document.createElement("span");
                number.dataset.line = String(index + 1);
                number.style.top = `${y - origin}px`;
                visible.append(number);
            }
            gutter.replaceChildren(visible);
        }
        function schedule() {
            if (!frame) frame = requestAnimationFrame(render);
        }
        const resize = new ResizeObserver(schedule);
        resize.observe(pre);
        pre.addEventListener("scroll", schedule, { passive: true });
        const content = new MutationObserver(() => { dirty = true; schedule(); });
        content.observe(pre, { characterData: true, childList: true, subtree: true });
        hosts.set(host, () => {
            cancelAnimationFrame(frame);
            content.disconnect();
            resize.disconnect();
            pre.removeEventListener("scroll", schedule);
        });
        schedule();
        document.fonts.ready.then(schedule);
    }
    function release() {
        for (const [host, dispose] of hosts) {
            if (!host.isConnected) { dispose(); hosts.delete(host); }
        }
    }
    // Only the first pass queries the whole document; later passes inspect the mutated subtrees.
    new MutationObserver((records) => {
        if (records.some(({ removedNodes }) => removedNodes.length)) release();
        addedViewports(records, selector, (host) => hosts.has(host)).forEach(attach);
    }).observe(document.documentElement, { childList: true, subtree: true });
    document.querySelectorAll(selector).forEach(attach);
}
// Returns the code viewports that mutation records add or complete, searching only added subtrees.
// Changes inside an attached viewport (highlighting, gutter numbers) are left to that viewport's own observers.
function addedViewports(records, selector, attached) {
    const found = new Set();
    for (const { target, addedNodes } of records) {
        const enclosing = target.closest?.(selector);
        if (enclosing && attached(enclosing)) continue;
        // A pre or gutter added later completes a viewport that could not attach earlier.
        if (enclosing) found.add(enclosing);
        for (const node of addedNodes) {
            if (node.nodeType !== 1) continue;
            if (node.matches(selector)) found.add(node);
            for (const host of node.querySelectorAll(selector)) found.add(host);
        }
    }
    return [...found];
}
if (typeof document !== "undefined") observeLineNumbers();
if (typeof document !== "undefined" && document.currentScript?.dataset.prism) {
    import(document.currentScript.dataset.prism).then(() => {
        Prism.languages.expression = { function: /\b(?:O|log|ln|exp|sqrt)\b/, number: /\b\d+(?:\.\d+)?\b/, operator: /[+*/^=−-]/, punctuation: /[(),]/, variable: /\b[a-zA-Z]\b/ };
        Prism.languages.identifier = { keyword: /\b(?:https?|doi|orcid|ror|ark|urn)(?=:)/i, number: /\d+/, punctuation: /[:/.#-]/ };
        Prism.languages.prompt = { variable: [/\$[\w-]+/, { pattern: /(^|\s)[/@][\w-]+/, lookbehind: true }], string: /`[^`]+`/ };
        window.acornSyntax = { highlight: (text, language) => highlightCode(Prism, text, language) };
    }).catch(() => {
        window.acornSyntax = { highlight: escapeCode };
    }).finally(() => window.dispatchEvent(new Event("acorn-syntax-ready")));
}

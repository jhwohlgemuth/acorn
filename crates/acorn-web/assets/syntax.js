function escapeCode(text) {
    return text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
}
// The YAML front matter that opens a Markdown document, with both of its `---` lines; empty without one.
function frontMatter(text) {
    return /^---[ \t]*\r?\n(?:[^]*?\n)?---[ \t]*(?=\r?\n|$)/.exec(text)?.[0] || "";
}
function highlightCode(Prism, text, language) {
    const aliases = { "json-ld": "json", jsonc: "javascript", cff: "yaml", powershell: "bash", "rdf-xml": "markup", xml: "markup", zon: "zig", text: "markdown" };
    const selected = aliases[language] || language;
    // Structured grammars tokenize long string lines linearly, so formatted metadata with long prose fields stays highlighted.
    const structured = ["diff", "javascript", "json", "turtle", "yaml", "zig"].includes(selected);
    const detected = selected === "auto" ? (/^\s*[[{]/.test(text) ? "json" : /^\s*</.test(text) ? "markup" : "markdown") : selected;
    // Front matter is YAML, which stays fast at lengths where a Markdown block would be left plain.
    const front = detected === "markdown" ? frontMatter(text) : "";
    if (front) return `<span class="token front-matter-block">${highlightCode(Prism, front, "yaml")}</span>${highlightCode(Prism, text.slice(front.length), "markdown")}`;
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
// Prism ships no Pikchr grammar and the vendored bundle leaves out its Mermaid one, so diagram source uses these. Labels
// and objects a diagram names itself are properties, the shapes it can draw are built in, and arrows are operators.
const diagramGrammars = {
    mermaid: {
        comment: { pattern: /%%.*/, greedy: true },
        string: { pattern: /"[^"\r\n]*"|\|[^|\r\n]*\|/, greedy: true },
        keyword: {
            pattern: /(^[ \t]*)(?:acc(?:Descr|Title)|activate|actor|alt|and|autonumber|axis|box|break|class(?:Def|Diagram)?|click|create|critical|dateFormat|deactivate|destroy|direction|else|end|erDiagram|flowchart|gantt|gitGraph|graph|journey|linkStyle|loop|mindmap|namespace|note|opt|option|par|participant|pie|quadrantChart|rect|requirementDiagram|section|sequenceDiagram|state(?:Diagram(?:-v2)?)?|style|subgraph|timeline|title|xychart-beta)\b/m,
            lookbehind: true,
        },
        "class-name": { pattern: /(:::)[\w-]+/, lookbehind: true },
        property: { pattern: /([\s,])[a-z][\w-]*(?=:[^:\s])/, lookbehind: true },
        number: /#[\da-f]{3,8}\b|\b\d+(?:\.\d+)?(?:px|%)?/i,
        operator: /:::|<?(?:-\.+-?|[-=]{2,}|\.{2,}|~{3})(?:>{1,2}|[xo)](?=[\s|]))?|<?->{1,2}/,
        punctuation: /[()[\]{};,:&]/,
    },
    pikchr: {
        comment: { pattern: /\/\*[\s\S]*?\*\/|(?:\/\/|#).*/, greedy: true },
        string: { pattern: /"(?:\\[\s\S]|[^"\\])*"/, greedy: true },
        property: /\b[A-Z]\w*\b/,
        variable: /[$@]\w+|\b[a-z]\w*(?=\s*[-+*/]?=(?!=))/,
        function: /\b(?:abs|cos|dist|int|max|min|sin|sqrt)(?=\()/,
        constant: { pattern: /(\.)(?:bot(?:tom)?|center|c|e|end|n|ne|nw|s|se|start|sw|t|top|w)\b/, lookbehind: true },
        builtin: /\b(?:arc|arrow|box|circle|cylinder|diamond|dot|ellipse|file|line|move|oval|spline|text)\b/,
        keyword: /\b(?:above|aligned|and|as|assert|at|behind|below|between|big|bold|ccw|center|chop|close|color|cw|dashed|define|diameter|dotted|down|even|fill|first|fit|from|go|heading|height|ht|invis(?:ible)?|italic|last|left|ljust|mono(?:space)?|of|previous|print|rad|radius|right|rjust|same|small|solid|the|then|thick|thickness|thin|this|to|until|up|vertex|way|wid|width|with)\b/,
        number: /\b0x[\da-f]+\b|(?:\b\d+(?:\.\d+)?|\B\.\d+)(?:cm|in|mm|nd|pc|pt|px|rd|st|th|%)?/i,
        operator: /<?->|<-|[-+*/=<>]/,
        punctuation: /[()[\]{};,:.]/,
    },
};
// Prism's Bash grammar colors only the commands it lists, so also color any other word that starts a command.
function nameShellCommands(Prism) {
    Prism.languages.bash["command-name"] = { pattern: /(^[ \t]*|[;|&][ \t]*)[a-z][\w.-]*(?=[ \t]|$)/im, lookbehind: true, greedy: true, alias: "function" };
}
if (typeof document !== "undefined") observeLineNumbers();
if (typeof document !== "undefined" && document.currentScript?.dataset.prism) {
    import(document.currentScript.dataset.prism).then(() => {
        Prism.languages.expression = { function: /\b(?:O|log|ln|exp|sqrt)\b/, number: /\b\d+(?:\.\d+)?\b/, operator: /[+*/^=−-]/, punctuation: /[(),]/, variable: /\b[a-zA-Z]\b/ };
        Prism.languages.identifier = { keyword: /\b(?:https?|doi|orcid|ror|ark|urn)(?=:)/i, number: /\d+/, punctuation: /[:/.#-]/ };
        Prism.languages.prompt = { variable: [/\$[\w-]+/, { pattern: /(^|\s)[/@][\w-]+/, lookbehind: true }], string: /`[^`]+`/ };
        Object.assign(Prism.languages, diagramGrammars);
        nameShellCommands(Prism);
        window.acornSyntax = { highlight: (text, language) => highlightCode(Prism, text, language) };
    }).catch(() => {
        window.acornSyntax = { highlight: escapeCode };
    }).finally(() => window.dispatchEvent(new Event("acorn-syntax-ready")));
}

import { defaultKeymap, history, historyKeymap } from "@codemirror/commands";
import { javascript } from "@codemirror/lang-javascript";
import { json } from "@codemirror/lang-json";
import { markdown } from "@codemirror/lang-markdown";
import { xml } from "@codemirror/lang-xml";
import { yaml, yamlFrontmatter } from "@codemirror/lang-yaml";
import { bracketMatching, foldable, foldAll, foldEffect, foldGutter, foldKeymap, forceParsing, indentOnInput, StreamLanguage, syntaxHighlighting, unfoldAll } from "@codemirror/language";
import { toml } from "@codemirror/legacy-modes/mode/toml";
import { turtle } from "@codemirror/legacy-modes/mode/turtle";
import { Compartment, EditorState, RangeSet, StateEffect, StateField } from "@codemirror/state";
import { closeSearchPanel, openSearchPanel, search, searchKeymap, searchPanelOpen } from "@codemirror/search";
import { Decoration, drawSelection, EditorView, GutterMarker, highlightActiveLine, highlightActiveLineGutter, hoverTooltip, keymap, lineNumberMarkers, lineNumbers } from "@codemirror/view";
import { classHighlighter } from "@lezer/highlight";
import { createEditorPopouts } from "./popout.js";
import { yamlScalarHighlighting } from "./yaml.js";

const languages = {
    expression: StreamLanguage.define({ token(stream) {
        if (stream.eatSpace()) return null;
        if (stream.match(/^(?:log|ln|exp|sqrt|O)\b/)) return "keyword";
        if (stream.match(/^\d+(?:\.\d+)?/)) return "number";
        if (stream.match(/^[a-zA-Z]+/)) return "variableName";
        stream.next(); return "operator";
    } }),
    identifier: StreamLanguage.define({ token(stream) {
        if (stream.match(/^(?:https?|doi|orcid|ror|ark|urn)(?=:)/i)) return "keyword";
        if (stream.match(/^\d+/)) return "number";
        stream.next(); return null;
    } }),
    javascript: javascript(), json: json(), markdown: [yamlFrontmatter({ content: markdown() }), yamlScalarHighlighting],
    toml: StreamLanguage.define(toml), turtle: StreamLanguage.define(turtle), xml: xml(), yaml: [yaml(), yamlScalarHighlighting],
};
function languageName(language, text) {
    const aliases = { cff: "yaml", "json-ld": "json", jsonc: "javascript", markup: "xml", "rdf-xml": "xml", text: "markdown", yml: "yaml", zon: "javascript" };
    const selected = aliases[language] || language;
    return selected === "auto" ? (/^\s*[[{]/.test(text) ? "json" : /^\s*</.test(text) ? "xml" : "markdown") : selected;
}
function foldDocument(view) {
    // Include offscreen regions after loading a file, while bounding synchronous parser work.
    forceParsing(view, view.state.doc.length, 100);
    const { state } = view;
    const effects = [];
    // Walk document lines, including those hidden inside existing or newly collected folds.
    for (let number = 1; number <= state.doc.lines; number++) {
        const line = state.doc.line(number);
        const range = foldable(state, line.from, line.to);
        if (range) effects.push(foldEffect.of(range));
    }
    if (effects.length) view.dispatch({ effects });
    return effects.length > 0;
}
const setDiagnosticMarks = StateEffect.define();
const pidDocumentation = {
    ark: "https://arks.org/about/ark-overview/",
    arxiv: "https://info.arxiv.org/help/arxiv_identifier.html",
    doi: "https://www.doi.org/the-identifier/resources/handbook/",
    handle: "https://handle.net/documentation.html",
    isbn: "https://www.isbn-international.org/content/what-isbn/10",
    isni: "https://www.iso.org/standard/87177.html",
    orcid: "https://info.orcid.org/what-is-orcid/",
    patent: "https://www.uspto.gov/patents/apply/applying-online/patent-number",
    raid: "https://documentation.raid.org/raid/what-is-raid",
    ror: "https://ror.org/about/faqs/",
    rrid: "https://www.rrids.org/rrid-system",
    swhid: "https://www.swhid.org/specification/v1.2/",
};
// What the editor marks and steps through. Issues come from a check, and fixes from Oakley: proposed, or already in the unsaved text.
const ANNOTATIONS = {
    changed: { kind: "fix", label: "Unsaved fix" },
    error: { kind: "issue", label: "Error" },
    proposed: { kind: "fix", label: "Suggested fix" },
    warning: { kind: "issue", label: "Warning" },
};
// At the same place, an error counts for more than a warning, and a fix that waits for a decision for more than one already made.
const LEADING = ["error", "proposed"];
const MARK_CLASSES = { fix: "cm-fix", issue: "cm-diagnostic" };
const emptyDiagnostics = { marks: Decoration.none, lines: RangeSet.empty, annotations: [], discoveries: [] };
class AnnotationLineMarker extends GutterMarker {
    constructor(severity) {
        super();
        const name = `${MARK_CLASSES[ANNOTATIONS[severity].kind]}-line`;
        this.elementClass = `${name} ${name}-${severity}`;
    }
}
const annotationLineMarkers = Object.fromEntries(Object.keys(ANNOTATIONS).map(severity => [severity, new AnnotationLineMarker(severity)]));
const noStops = () => ({ fix: { index: -1, locations: [] }, issue: { index: -1, locations: [] } });
const diagnosticMarks = StateField.define({
    create: () => emptyDiagnostics,
    update(diagnostics, transaction) {
        if (transaction.docChanged) return emptyDiagnostics;
        return transaction.effects.find(effect => effect.is(setDiagnosticMarks))?.value ?? diagnostics;
    },
    provide: field => [EditorView.decorations.from(field, value => value.marks), lineNumberMarkers.from(field, value => value.lines)],
});
function acceptLabel(places) { return places > 1 ? `Accept in ${places} places` : "Accept"; }
// The one change from `doc` to `value`, when it is within `range`.
function changeWithin(doc, value, range) {
    const old = doc.toString();
    const text = value.replace(/\r\n?/g, "\n");
    let from = 0;
    let to = old.length;
    let end = text.length;
    while (from < to && from < end && old[from] === text[from]) from++;
    while (to > from && end > from && old[to - 1] === text[end - 1]) { to--; end--; }
    return range && range.from <= from && to <= range.to ? { from, to, insert: text.slice(from, end) } : null;
}
function diagnosticTooltip(issue, view) {
    const discovered = issue.severity === "discovered";
    const dom = document.createElement("div");
    dom.className = "cm-diagnostic-tooltip";
    dom.dataset.severity = issue.severity;
    if (discovered) dom.dataset.pid = issue.kind;
    dom.setAttribute("role", "tooltip");
    const heading = document.createElement("div");
    heading.className = "cm-diagnostic-tooltip-heading";
    const badge = document.createElement("strong");
    badge.className = "cm-diagnostic-tooltip-badge";
    badge.textContent = discovered ? issue.kind.toUpperCase() : ANNOTATIONS[issue.severity].label;
    const location = document.createElement("span");
    location.textContent = `Line ${issue.line}`;
    heading.append(badge, location);
    dom.append(heading);
    if (issue.path || discovered) {
        const path = document.createElement("div");
        path.className = "cm-diagnostic-tooltip-path";
        path.textContent = discovered ? issue.normalized : issue.path;
        dom.append(path);
    }
    const { change } = issue;
    for (const [tag, text] of [["del", change?.before], ["ins", change?.after]]) {
        if (!text?.trim()) continue;
        const block = document.createElement("pre");
        const part = document.createElement(tag);
        part.textContent = text;
        block.append(part);
        dom.append(block);
    }
    for (const message of change ? [change.reason].filter(Boolean) : issue.messages || []) {
        const body = document.createElement("p");
        body.textContent = message;
        dom.append(body);
    }
    if (discovered && pidDocumentation[issue.kind]) {
        const link = document.createElement("a");
        link.href = pidDocumentation[issue.kind];
        link.target = "_blank";
        link.rel = "noopener noreferrer";
        link.textContent = `About ${issue.kind.toUpperCase()} ↗`;
        dom.append(link);
    }
    if (issue.fix && !view.state.readOnly) {
        const actions = document.createElement("div");
        actions.className = "cm-fix-actions";
        for (const accepted of [true, false]) {
            const button = document.createElement("button");
            button.type = "button";
            button.className = `copy-code ${accepted ? "editor-fix-accept" : "editor-fix-decline"}`;
            button.textContent = accepted ? acceptLabel(issue.places) : "Decline";
            button.addEventListener("click", () => window.acornEditors.decideFix(view.dom.closest(".code-editor")?.querySelector("textarea")?.id, accepted, issue.fix));
            actions.append(button);
        }
        dom.append(actions);
    }
    return { dom };
}
const diagnosticHover = hoverTooltip((view, pos) => {
    const diagnostics = view.state.field(diagnosticMarks);
    const covers = ({ from, to }) => from <= pos && pos <= to;
    const covering = kind => diagnostics.annotations.filter(annotation => annotation.kind === kind && covers(annotation));
    const annotations = [...covering("issue").slice(0, 1), ...covering("fix").slice(0, 2)];
    const found = annotations.length ? annotations : diagnostics.discoveries.filter(covers).slice(0, 1);
    return found.length ? found.map(annotation => ({ pos: annotation.from, end: annotation.to, above: true, create: () => diagnosticTooltip(annotation, view) })) : null;
}, { hideOnChange: true, hideOn: transaction => transaction.effects.some(effect => effect.is(setDiagnosticMarks)) });
const searchOptionGlyphs = { case: "Aa", re: ".*", word: "ab" };
function nestSearchOptions(panel) {
    const field = panel.querySelector("input[name=search]");
    const wrapper = document.createElement("div");
    const options = document.createElement("span");
    wrapper.className = "cm-search-field";
    options.className = "cm-search-options";
    field.replaceWith(wrapper);
    wrapper.append(field, options);
    [...panel.querySelectorAll("label")].filter(label => label.querySelector("input[type=checkbox]")).forEach((label) => {
        const checkbox = label.querySelector("input[type=checkbox]");
        const text = [...label.childNodes].filter(node => node.nodeType === Node.TEXT_NODE).map(node => node.textContent).join("").trim();
        const name = document.createElement("span");
        const glyph = document.createElement("span");
        label.childNodes.forEach(node => node.nodeType === Node.TEXT_NODE && node.remove());
        name.className = "cm-search-option-name";
        name.textContent = text;
        glyph.className = "cm-search-option-glyph";
        glyph.setAttribute("aria-hidden", "true");
        glyph.textContent = searchOptionGlyphs[checkbox.name] ?? text;
        label.className = "cm-search-option";
        label.dataset.option = checkbox.name;
        label.title = text.charAt(0).toUpperCase() + text.slice(1);
        label.append(name, glyph);
        options.append(label);
    });
    panel.querySelectorAll("br, button[name=close]").forEach(node => node.remove());
    [["prev", "Prev", "Previous match (Shift+Enter)", "M7 1 1 5l6 4z"], ["next", "Next", "Next match (Enter)", "M3 1l6 4-6 4z"]].forEach(([name, word, title, path]) => {
        const button = panel.querySelector(`button[name=${name}]`);
        const glyph = document.createElementNS("http://www.w3.org/2000/svg", "svg");
        const shape = document.createElementNS("http://www.w3.org/2000/svg", "path");
        const text = document.createElement("span");
        glyph.setAttribute("viewBox", "0 0 10 10");
        glyph.setAttribute("aria-hidden", "true");
        glyph.classList.add("cm-search-step-glyph");
        shape.setAttribute("d", path);
        glyph.append(shape);
        text.textContent = word;
        button.classList.add("cm-search-step");
        button.title = title;
        button.setAttribute("aria-label", title.replace(/ \(.*\)$/, ""));
        button.replaceChildren(...(name === "prev" ? [glyph, text] : [text, glyph]));
    });
    panel.querySelector("button[name=next]").before(panel.querySelector("button[name=prev]"));
    [panel.querySelector("button[name=replace]")].filter(Boolean).forEach(one => combineReplaceButtons(panel, one, panel.querySelector("button[name=replaceAll]")));
    panel.dataset.optionsNested = "true";
}
function combineReplaceButtons(panel, one, all) {
    const action = document.createElement("div");
    const scope = document.createElement("div");
    const run = document.createElement("button");
    const choose = (value) => {
        action.dataset.scope = value;
        scope.querySelectorAll("button").forEach(button => button.setAttribute("aria-pressed", String(button.dataset.scope === value)));
        run.title = value === "all" ? "Replace every match" : "Replace the current match";
    };
    action.className = "cm-replace-action";
    scope.className = "cm-replace-scope choice-bar";
    scope.setAttribute("role", "group");
    scope.setAttribute("aria-label", "Replace scope");
    ["one", "all"].forEach((value) => {
        const button = document.createElement("button");
        button.type = "button";
        button.dataset.scope = value;
        button.textContent = value;
        button.setAttribute("aria-label", `Replace ${value}`);
        button.addEventListener("click", () => choose(value));
        scope.append(button);
    });
    run.type = "button";
    run.className = "cm-button";
    run.name = "replaceSelected";
    run.textContent = one.textContent;
    run.addEventListener("click", () => (action.dataset.scope === "all" ? all : one).click());
    one.hidden = true;
    all.hidden = true;
    action.append(run, scope);
    all.after(action);
    choose("one");
}
const searchFieldOptions = EditorView.updateListener.of((update) => {
    update.view.dom.querySelectorAll(".cm-search:not([data-options-nested])").forEach(nestSearchOptions);
    update.view.dom.closest(".code-editor")?.querySelector(".editor-find-toggle")?.setAttribute("aria-pressed", String(searchPanelOpen(update.state)));
});
const FONT_STEPS = { max: 6, min: -2 };
// How long the keyboard waits for a bar that hid. New text has no marks until its own arrive, in an editor tab from another window.
const MARKS_MS = 500;
// A bar shows its first annotation until someone goes to one.
function displayedStop({ index, locations }) {
    return locations.length && index < 0 ? 0 : index;
}
function sourcePosition(doc, lineNumber, characterNumber) {
    if (!Number.isInteger(lineNumber) || lineNumber < 1 || lineNumber > doc.lines || !Number.isInteger(characterNumber) || characterNumber < 1) return null;
    const line = doc.line(lineNumber);
    const characters = Array.from(line.text);
    return characterNumber <= characters.length + 1 ? line.from + characters.slice(0, characterNumber - 1).join("").length : null;
}
function installEditors() {
    const editors = new Map();
    const popouts = createEditorPopouts();
    function setFullscreen(host, active) {
        const id = host.querySelector("textarea")?.id;
        const locked = popouts.isPopout(id);
        if (locked && !active) return;
        host.classList.toggle("is-fullscreen", active);
        document.body.classList.toggle("editor-fullscreen-open", active);
        const button = host.querySelector(".editor-fullscreen-toggle");
        if (button) {
            button.disabled = locked;
            button.setAttribute("title", locked ? "Full screen is fixed in this tab" : active ? "Exit full screen (Esc)" : "Full screen (Esc to exit)");
            button.setAttribute("aria-label", active ? "Exit full screen" : "Full screen");
        }
        find(id)?.view.requestMeasure();
    }
    function updateAnnotationControls(host, editor) {
        host.querySelectorAll(".editor-annotation-nav").forEach((controls) => {
            const stops = editor.stops[controls.dataset.kind];
            const count = stops.locations.length;
            const displayedIndex = displayedStop(stops);
            controls.hidden = count === 0;
            const position = controls.querySelector(".editor-annotation-position");
            const label = `${displayedIndex + 1} of ${count}`;
            if (position && position.textContent !== label) position.textContent = label;
            const message = controls.querySelector(".editor-annotation-message");
            const active = stops.locations[displayedIndex];
            const description = active ? `${ANNOTATIONS[active.severity].label}, line ${active.line}: ${active.messages.join("; ")}` : "";
            if (message && message.textContent !== description) message.textContent = description;
            if (message) message.dataset.severity = active?.severity || "";
            if (description) controls.title = description;
            else controls.removeAttribute("title");
            const decision = controls.querySelector(".editor-fix-decision");
            const focused = controls.contains(document.activeElement) ? document.activeElement : null;
            if (decision) {
                decision.hidden = !active?.fix;
                const accept = decision.querySelector(".editor-fix-accept");
                const text = acceptLabel(stops.locations.filter(({ fix }) => fix === active?.fix).length);
                if (accept.textContent !== text) accept.textContent = text;
                accept.setAttribute("aria-label", text.replace("Accept", "Accept fix"));
            }
            // A decision can take away its own button, or the whole bar. The keyboard stays as near as it can.
            if (focused && controls.hidden) awaitMarks(editor, controls);
            else if (!controls.hidden && editor.waiting?.controls === controls) {
                clearTimeout(editor.waiting.timer);
                editor.waiting = null;
                if (isKeyboardIdle(controls)) focusControl(controls);
            } else if (focused?.closest("[hidden]")) focusControl(controls);
        });
    }
    // Whether nothing that is shown has the focus, apart from `controls`. A hidden element can keep it until the page is drawn.
    function isKeyboardIdle(controls) {
        const active = document.activeElement;
        return !active || active === document.body || controls.contains(active);
    }
    function focusControl(controls) {
        const accept = controls.querySelector(".editor-fix-decision:not([hidden]) .editor-fix-accept");
        (accept ?? controls.querySelector("[aria-keyshortcuts=ArrowRight]")).focus({ preventScroll: true });
    }
    // The bar that had the focus is hidden. The keyboard goes to the text unless the bar is back soon; on a phone that would open the on-screen one.
    function awaitMarks(editor, controls) {
        clearTimeout(editor.waiting?.timer);
        const timer = setTimeout(() => {
            editor.waiting = null;
            if (controls.isConnected && isKeyboardIdle(controls) && !matchMedia("(pointer: coarse)").matches) editor.view.focus();
        }, MARKS_MS);
        editor.waiting = { controls, timer };
    }
    function mount(host) {
        if (editors.has(host)) return;
        const input = host.querySelector("textarea");
        const surface = host.querySelector(".editor-surface");
        if (!input || !surface) return;
        const language = new Compartment();
        const wrapping = new Compartment();
        let accessibleLabel = input.getAttribute("aria-label") || "Code";
        let mode = languageName(host.dataset.language, input.value);
        let external = false;
        let editVersion = 0;
        let wrapped = true;
        const extensions = [
            EditorState.readOnly.of(input.readOnly), EditorView.editable.of(!input.readOnly),
            lineNumbers(), foldGutter(), history(), drawSelection(), diagnosticMarks, diagnosticHover, bracketMatching(), indentOnInput(), search({ top: true }), searchFieldOptions,
            highlightActiveLine(), highlightActiveLineGutter(),
            syntaxHighlighting(classHighlighter),
            keymap.of([...searchKeymap, ...foldKeymap.map(binding => binding.run === foldAll ? { ...binding, run: foldDocument } : binding), ...defaultKeymap, ...historyKeymap]),
            EditorView.contentAttributes.of(() => ({ id: `${input.id}-editor`, "aria-label": accessibleLabel, "aria-readonly": String(input.readOnly), tabindex: "0", spellcheck: "false", autocapitalize: "off" })),
            EditorView.updateListener.of((update) => {
                if (!update.docChanged || external) return;
                const editor = editors.get(host);
                if (editor) {
                    editor.decided = null;
                    editor.stops = noStops();
                    updateAnnotationControls(host, editor);
                }
                const text = update.state.doc.toString();
                const version = ++editVersion;
                input.value = text;
                queueMicrotask(() => {
                    if (version !== editVersion || !host.isConnected) return;
                    input.value = text;
                    input.dispatchEvent(new Event("input", { bubbles: true }));
                });
            }),
        ];
        const state = (text) => EditorState.create({ doc: text, extensions: [extensions, language.of(languages[mode] || []), wrapping.of(wrapped ? EditorView.lineWrapping : [])] });
        const view = new EditorView({ parent: surface, state: state(input.value) });
        const grip = document.createElement("div");
        grip.className = "editor-resize-handle";
        grip.tabIndex = 0;
        grip.setAttribute("role", "separator");
        grip.setAttribute("aria-orientation", "horizontal");
        grip.setAttribute("aria-label", `Resize ${accessibleLabel} editor`);
        const minimumHeight = matchMedia("(pointer: coarse)").matches ? 120 : 86;
        grip.setAttribute("aria-valuemin", String(minimumHeight));
        grip.setAttribute("aria-valuemax", "2048");
        grip.title = "Drag to resize · Up/Down arrows to adjust height";
        function resize(height) {
            const size = Math.round(Math.max(minimumHeight, Math.min(2048, height)));
            surface.style.height = `${size}px`;
            grip.setAttribute("aria-valuenow", String(size));
            grip.setAttribute("aria-valuetext", `${size} pixels`);
            view.requestMeasure();
        }
        let drag;
        grip.addEventListener("pointerdown", event => {
            if (event.button !== 0 || !event.isPrimary) return;
            event.preventDefault();
            grip.focus({ preventScroll: true });
            drag = { y: event.clientY, height: surface.getBoundingClientRect().height };
            grip.setPointerCapture(event.pointerId);
        });
        grip.addEventListener("pointermove", event => {
            if (drag && grip.hasPointerCapture(event.pointerId)) resize(drag.height + event.clientY - drag.y);
        });
        grip.addEventListener("pointerup", event => { if (grip.hasPointerCapture(event.pointerId)) grip.releasePointerCapture(event.pointerId); });
        grip.addEventListener("lostpointercapture", () => { drag = undefined; });
        grip.addEventListener("keydown", event => {
            if (event.key !== "ArrowUp" && event.key !== "ArrowDown") return;
            event.preventDefault();
            resize(surface.getBoundingClientRect().height + (event.key === "ArrowUp" ? -24 : 24));
        });
        surface.append(grip);
        host.classList.add("cm-ready");
        grip.setAttribute("aria-valuenow", String(Math.round(surface.getBoundingClientRect().height)));
        const record = { accepting: null, decided: null, view, stops: noStops(), waiting: null, sync(value, requestedLanguage, label) {
            const nextLabel = label || input.getAttribute("aria-label") || "Code";
            const relabeled = nextLabel !== accessibleLabel;
            accessibleLabel = nextLabel;
            grip.setAttribute("aria-label", `Resize ${accessibleLabel} editor`);
            const next = value ?? view.state.doc.toString();
            const nextMode = languageName(requestedLanguage, next);
            const effects = mode === nextMode ? [] : [language.reconfigure(languages[nextMode] || [])];
            mode = nextMode;
            const replaced = value !== null && value !== view.state.doc.toString();
            if (replaced || effects.length || relabeled) {
                external = true;
                try {
                    // An accepted fix is an edit of this text: it can be undone, and the text stays where it is.
                    const accepted = replaced && !effects.length ? changeWithin(view.state.doc, value, record.accepting) : null;
                    if (accepted) view.dispatch({ changes: accepted, userEvent: "input.fix" });
                    else if (replaced) view.setState(state(value));
                    else view.dispatch({ effects });
                }
                finally { external = false; }
            }
            if (replaced) {
                record.accepting = null;
                record.stops = noStops();
                updateAnnotationControls(host, record);
            }
        }, toggleWrap() {
            wrapped = !wrapped;
            view.dispatch({ effects: wrapping.reconfigure(wrapped ? EditorView.lineWrapping : []) });
            const button = host.querySelector(".editor-wrap-toggle");
            button?.setAttribute("aria-pressed", String(wrapped));
            button?.setAttribute("title", wrapped ? "Disable word wrap" : "Enable word wrap");
        } };
        editors.set(host, record);
        const pending = window.acornPendingEditorReveal;
        if (pending?.id === input.id) {
            delete window.acornPendingEditorReveal;
            queueMicrotask(() => window.acornEditors?.reveal(input.id, pending.line, pending.character, pending.endLine, pending.endCharacter));
        }
    }
    function discover() {
        for (const [host, editor] of editors) {
            if (!host.isConnected) {
                if (host.classList.contains("is-fullscreen")) document.body.classList.remove("editor-fullscreen-open");
                editor.view.destroy(); editors.delete(host);
            } else updateAnnotationControls(host, editor);
        }
        document.querySelectorAll(".code-editor").forEach(host => {
            mount(host);
            popouts.refresh(host);
            if (popouts.isPopout(host.querySelector("textarea")?.id) && !host.classList.contains("is-fullscreen")) setFullscreen(host, true);
        });
    }
    function find(id) { return editors.get(document.getElementById(id)?.closest(".code-editor")); }
    function revealHere(id, lineNumber, characterNumber, endLineNumber, endCharacterNumber, center) {
        discover();
        const editor = find(id);
        if (!editor) return;
        const view = editor.view;
        const anchor = sourcePosition(view.state.doc, lineNumber, characterNumber);
        if (anchor === null) return;
        unfoldAll(view);
        const line = view.state.doc.line(lineNumber);
        const head = sourcePosition(view.state.doc, endLineNumber, endCharacterNumber) ?? Math.min(line.to, anchor + (Array.from(line.text)[characterNumber - 1]?.length || 0));
        view.dispatch({ selection: { anchor, head }, ...(center ? { effects: EditorView.scrollIntoView(anchor, { y: "center" }) } : { scrollIntoView: true }) });
        view.focus();
        // Going to an annotation of one kind leaves the place among the others.
        for (const stops of Object.values(editor.stops)) {
            const index = stops.locations.findIndex(location => location.from === anchor && (location.to === null || location.to === head));
            if (index >= 0) stops.index = index;
        }
        updateAnnotationControls(view.dom.closest(".code-editor"), editor);
    }
    window.acornEditors = {
        sync(id, value, language, label) {
            discover();
            find(id)?.sync(value, language, label);
            if (value !== null) document.getElementById(id)?.dispatchEvent(new CustomEvent("acorn-editor-sync", { bubbles: true, detail: value }));
        },
        setDiagnostics(id, diagnostics, source) {
            discover();
            const editor = find(id);
            const view = editor?.view;
            if (!view || view.state.doc.toString() !== source) return;
            const grouped = new Map();
            const discovered = [];
            const discoveries = [];
            const lines = { fix: new Map(), issue: new Map() };
            const locations = { fix: new Map(), issue: new Map() };
            for (const diagnostic of diagnostics) {
                const { severity } = diagnostic;
                const kind = Object.hasOwn(ANNOTATIONS, severity) ? ANNOTATIONS[severity].kind : null;
                if (!kind && severity !== "discovered") continue;
                const from = sourcePosition(view.state.doc, diagnostic.line, diagnostic.character);
                const to = sourcePosition(view.state.doc, diagnostic.endLine, diagnostic.endCharacter);
                if (from === null) continue;
                if (severity === "discovered") {
                    if (to !== null && from < to) {
                        const pid = typeof diagnostic.kind === "string" ? diagnostic.kind.toLowerCase() : "";
                        discovered.push(Decoration.mark({ class: "cm-discovered-pid", attributes: { "data-pid": pid } }).range(from, to));
                        discoveries.push({ from, to, severity, kind: pid, normalized: diagnostic.normalized, line: diagnostic.line });
                    }
                    continue;
                }
                const leads = LEADING.includes(severity);
                const fix = typeof diagnostic.fix === "string" ? diagnostic.fix : "";
                const locationKey = `${from}:${to ?? from}:${fix}`;
                if (!locations[kind].has(locationKey)) locations[kind].set(locationKey, {
                    from, to, line: diagnostic.line, character: diagnostic.character,
                    endLine: diagnostic.endLine, endCharacter: diagnostic.endCharacter,
                    severity, fix, messages: [],
                });
                const location = locations[kind].get(locationKey);
                if (leads) location.severity = severity;
                if (typeof diagnostic.message === "string" && !location.messages.includes(diagnostic.message)) location.messages.push(diagnostic.message);
                const lastLine = view.state.doc.lineAt(to !== null && to > from ? to - 1 : from).number;
                for (let number = diagnostic.line; number <= lastLine; number++) {
                    const offset = view.state.doc.line(number).from;
                    if (leads || !lines[kind].has(offset)) lines[kind].set(offset, severity);
                }
                if (to === null || from >= to) continue;
                const key = `${kind}:${from}:${to}:${fix}`;
                if (!grouped.has(key)) grouped.set(key, {
                    from, to, fix, kind, line: diagnostic.line, path: diagnostic.path, severity, messages: new Set(),
                    change: typeof diagnostic.after === "string" ? { after: diagnostic.after, before: diagnostic.before, reason: diagnostic.reason } : null,
                });
                const annotation = grouped.get(key);
                if (leads) annotation.severity = severity;
                if (typeof diagnostic.message === "string") annotation.messages.add(diagnostic.message);
            }
            const annotations = Array.from(grouped.values()).sort((left, right) => (left.to - left.from) - (right.to - right.from) || left.from - right.from);
            const places = Array.from(locations.fix.values());
            for (const annotation of annotations) annotation.places = places.filter(({ fix }) => fix === annotation.fix).length;
            const marks = annotations.map(({ from, kind, severity, to }) => Decoration.mark({ class: `${MARK_CLASSES[kind]} ${MARK_CLASSES[kind]}-${severity}` }).range(from, to));
            const markers = Object.values(lines).flatMap(found => Array.from(found)).map(([offset, severity]) => annotationLineMarkers[severity].range(offset));
            view.dispatch({ effects: setDiagnosticMarks.of({ marks: Decoration.set([...marks, ...discovered], true), lines: RangeSet.of(markers, true), annotations, discoveries }) });
            for (const [kind, stops] of Object.entries(editor.stops)) {
                const active = stops.locations[stops.index];
                stops.locations = Array.from(locations[kind].values()).sort((left, right) => left.from - right.from || (left.to ?? left.from) - (right.to ?? right.from));
                stops.index = active ? stops.locations.findIndex(location => location.from === active.from && location.to === active.to && location.fix === active.fix) : -1;
            }
            // After a decision, the bar goes on to the next fix that waits for one.
            const { decided, stops: { fix: { locations: fixes } } } = editor;
            if (decided !== null && fixes.length) {
                const next = fixes.findIndex(({ fix, from }) => fix && from >= decided);
                editor.stops.fix.index = next < 0 ? fixes.findIndex(({ fix }) => fix) : next;
                editor.decided = null;
            }
            updateAnnotationControls(view.dom.closest(".code-editor"), editor);
        },
        reveal(id, lineNumber, characterNumber, endLineNumber, endCharacterNumber, center = false) {
            if (!popouts.reveal(id, lineNumber, characterNumber, endLineNumber, endCharacterNumber)) revealHere(id, lineNumber, characterNumber, endLineNumber, endCharacterNumber, center);
        },
        // Goes to the previous (-1) or next (1) annotation of one kind, "issue" or "fix".
        navigateAnnotation(id, kind, direction) {
            discover();
            const editor = find(id);
            const stops = editor?.stops[kind];
            if (!stops?.locations.length) return;
            const host = editor.view.dom.closest(".code-editor");
            const controls = host?.querySelector(`.editor-annotation-nav[data-kind="${kind}"]`);
            const activeControl = controls?.contains(document.activeElement) ? document.activeElement : null;
            const count = stops.locations.length;
            const index = (displayedStop(stops) + direction + count) % count;
            const target = stops.locations[index];
            window.acornEditors.reveal(id, target.line, target.character, target.endLine, target.endCharacter, true);
            stops.index = index;
            updateAnnotationControls(host, editor);
            activeControl?.focus({ preventScroll: true });
            requestAnimationFrame(() => {
                if (stops.index !== index || host?.classList.contains("is-fullscreen")) return;
                const rect = editor.view.coordsAtPos(target.from);
                if (!rect) return;
                const viewport = window.visualViewport;
                const middle = viewport ? viewport.offsetTop + viewport.height / 2 : window.innerHeight / 2;
                window.scrollBy(0, (rect.top + rect.bottom) / 2 - middle);
            });
        },
        // Accepts or declines a suggested fix: the one that the bar shows unless `chosen` names another.
        decideFix(id, accepted, chosen) {
            const editor = find(id);
            const stops = editor?.stops.fix;
            const fix = chosen ?? stops?.locations[displayedStop(stops)]?.fix;
            const places = fix ? stops.locations.filter(location => location.fix === fix) : [];
            if (!places.length || editor.view.state.readOnly) return;
            const { doc } = editor.view.state;
            const first = doc.lineAt(Math.min(...places.map(({ from }) => from))).number;
            const last = doc.lineAt(Math.max(...places.map(({ from, to }) => to ?? from))).number;
            editor.accepting = accepted ? { from: doc.line(Math.max(1, first - 1)).from, to: doc.line(Math.min(doc.lines, last + 1)).to } : null;
            editor.decided = Math.min(...places.map(({ from }) => from));
            if (!popouts.decideFix(fix, accepted)) Object.assign(editor, { accepting: null, decided: null });
        },
        toggleFullscreen(id) {
            discover();
            const host = document.getElementById(id)?.closest(".code-editor");
            const view = find(id)?.view;
            if (!host || !view || popouts.isPopout(id)) return;
            setFullscreen(host, !host.classList.contains("is-fullscreen"));
            view.focus();
        },
        openInNewTab(id, state) {
            if (find(id)) popouts.open(id, state);
        },
        shareFixes() { popouts.shareFixes(); },
        syncPopoutInput(id, value) { popouts.sendInput(id, value); },
        fold(id) { const editor = find(id); if (editor) { foldDocument(editor.view); editor.view.focus(); } },
        expand(id) { const editor = find(id); if (editor) { unfoldAll(editor.view); editor.view.focus(); } },
        openFind(id) { const editor = find(id); if (editor) openSearchPanel(editor.view); },
        toggleFind(id) {
            const view = find(id)?.view;
            if (view) (searchPanelOpen(view.state) ? closeSearchPanel : openSearchPanel)(view);
        },
        // Steps the size by `change` (-1 or 1) within FONT_STEPS, or returns to the default when `change` is 0.
        changeFontSize(id, change) {
            const host = document.getElementById(id)?.closest(".code-editor");
            if (!host || ![-1, 0, 1].includes(change)) return;
            const current = Number(host.dataset.fontStep) || 0;
            const step = change === 0 ? 0 : Math.min(FONT_STEPS.max, Math.max(FONT_STEPS.min, current + change));
            if (step === 0) delete host.dataset.fontStep;
            else host.dataset.fontStep = String(step);
            host.style.setProperty("--editor-font-step", String(step));
            const limits = { decrease: step <= FONT_STEPS.min, increase: step >= FONT_STEPS.max, reset: step === 0 };
            host.querySelectorAll(".editor-font-size button").forEach(button => { button.disabled = Boolean(limits[button.dataset.fontChange]); });
            find(id)?.view.requestMeasure();
        },
        toggleWrap(id) { find(id)?.toggleWrap(); },
    };
    new MutationObserver((records) => {
        if (records.some(({ target }) => !target.closest?.(".cm-editor"))) discover();
    }).observe(document.documentElement, { childList: true, subtree: true });
    document.addEventListener("keydown", event => {
        if (event.key.toLowerCase() === "s" && (event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey) {
            const save = event.target.closest?.(".code-editor")?.querySelector(".editor-save-action");
            if (save) {
                event.preventDefault();
                event.stopPropagation();
                if (!event.repeat && !save.disabled) save.click();
            }
        }
        if (event.key.toLowerCase() === "r" && event.ctrlKey && !event.altKey && !event.metaKey && !event.shiftKey) {
            const run = document.querySelector(".code-editor.is-fullscreen .editor-run-action");
            if (run) {
                event.preventDefault();
                event.stopPropagation();
                if (!event.repeat && !run.disabled) run.click();
            }
            return;
        }
        if ((event.key === "ArrowLeft" || event.key === "ArrowRight") && !event.altKey && !event.ctrlKey && !event.metaKey && !event.shiftKey) {
            const controls = event.target.closest?.(".editor-annotation-nav:not([hidden])");
            const id = controls?.closest(".code-editor")?.querySelector("textarea")?.id;
            if (id) {
                event.preventDefault();
                window.acornEditors.navigateAnnotation(id, controls.dataset.kind, event.key === "ArrowLeft" ? -1 : 1);
            }
            return;
        }
        if (event.key !== "Escape") return;
        const host = document.querySelector(".code-editor.is-fullscreen");
        const id = host?.querySelector("textarea")?.id;
        if (!host || popouts.isPopout(id)) return;
        event.preventDefault();
        event.stopPropagation();
        window.acornEditors.toggleFullscreen(id);
    }, true);
    discover();
    window.dispatchEvent(new Event("acorn-editors-ready"));
}
if (typeof document !== "undefined") installEditors();

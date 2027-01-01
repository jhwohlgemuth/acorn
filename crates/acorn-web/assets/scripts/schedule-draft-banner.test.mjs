import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { runInNewContext } from "node:vm";
import test from "node:test";

const source = await readFile(new URL("./schedule-draft-banner.js", import.meta.url), "utf8");
const rect = (left, top, width, height) => ({ bottom: top + height, height, left, right: left + width, top, width });
// Where the notice is in a window of 1000 by 800 pixels.
const PLACES = {
    "bottom-left": rect(20, 640, 400, 100),
    "bottom-right": rect(580, 640, 400, 100),
    "top-left": rect(20, 20, 400, 100),
    "top-right": rect(580, 20, 400, 100),
};

function page({ chat = null, controls = [] } = {}) {
    let now = 0;
    let nextId = 0;
    const timers = new Map();
    const classes = new Set();
    const shown = { chat, controls };
    const observers = { mutation: [], size: [] };
    const observer = (kind) => class {
        constructor(callback) { this.callback = callback; }
        disconnect() { observers[kind] = observers[kind].filter((other) => other !== this); }
        observe() { if (!observers[kind].includes(this)) observers[kind].push(this); }
    };
    const properties = new Map();
    const banner = {
        classList: { add: (name) => classes.add(name), contains: (name) => classes.has(name), remove: (name) => classes.delete(name) },
        dataset: {},
        getBoundingClientRect: () => PLACES[banner.dataset.place],
        querySelector: () => ({ animate: () => ({ cancel() {} }) }),
        style: {},
    };
    const dock = { addEventListener() {}, removeEventListener() {} };
    const node = (box) => ({ checkVisibility: () => true, getBoundingClientRect: () => box });
    const document = {
        documentElement: { style: { setProperty: (name, value) => properties.set(name, value) } },
        querySelector: (selector) => (selector === ".editor-draft" ? banner : dock),
        querySelectorAll: (selector) => (selector.includes(".oakley-chat") ? [shown.chat].filter(Boolean) : shown.controls).map(node),
    };
    const setTimeout = (callback, delay) => {
        const id = ++nextId;
        timers.set(id, { at: now + delay, callback });
        return id;
    };
    const environment = {
        clearTimeout: (id) => timers.delete(id),
        document,
        matchMedia: () => ({ matches: false }),
        MutationObserver: observer("mutation"),
        ResizeObserver: observer("size"),
        setTimeout,
        window: { addEventListener() {}, removeEventListener() {} },
    };
    return {
        advance(duration) {
            const target = now + duration;
            const due = () => [...timers].filter(([, timer]) => timer.at <= target).sort((a, b) => a[1].at - b[1].at)[0];
            for (let task = due(); task; task = due()) {
                timers.delete(task[0]);
                now = task[1].at;
                task[1].callback();
            }
            now = target;
        },
        dockChanges(chat) {
            shown.chat = chat;
            for (const { callback } of observers.mutation) callback();
        },
        edit: () => runInNewContext(source, { ...environment }),
        isVisible: () => classes.has("is-visible"),
        observers,
        place: () => banner.dataset.place,
        properties,
    };
}

test("draft banner closes ten seconds after the latest edit", () => {
    const { advance, edit, isVisible, observers } = page();
    edit();
    advance(100);
    edit();
    advance(299);
    assert.equal(isVisible(), false);
    advance(1);
    assert.equal(isVisible(), true);

    advance(9000);
    edit();
    advance(300);
    edit();
    advance(300);
    edit();
    advance(9999);
    assert.equal(isVisible(), true);
    assert.deepEqual([observers.mutation.length, observers.size.length], [1, 1], "every edit replaces what the last one watched");
    advance(1);
    assert.equal(isVisible(), false);
    assert.deepEqual([observers.mutation.length, observers.size.length], [0, 0]);
});
test("draft banner keeps clear of the chat and the controls", () => {
    const placed = (options) => {
        const { advance, edit, isVisible, place } = page(options);
        edit();
        advance(300);
        return [place(), isVisible()];
    };
    assert.deepEqual(placed(), ["bottom-right", true]);
    assert.deepEqual(placed({ chat: rect(500, 0, 500, 800) }), ["bottom-left", true], "the chat is docked at the right");
    assert.deepEqual(placed({ chat: rect(0, 400, 1000, 400) }), ["top-right", true], "the chat is docked at the bottom");
    assert.deepEqual(placed({ controls: [rect(600, 700, 300, 30)] }), ["bottom-left", true], "the run buttons are at the bottom");
    assert.deepEqual(placed({ chat: rect(500, 0, 500, 800), controls: [rect(0, 600, 1000, 100)] }), ["top-left", true]);
    assert.equal(placed({ chat: rect(0, 0, 1000, 800) })[1], false, "the chat covers everything");
});
test("draft banner moves out of the way of a chat that opens, and then stays", () => {
    const { advance, dockChanges, edit, isVisible, place, properties } = page();
    edit();
    advance(300);
    assert.equal(properties.get("--draft-height"), "100px", "the notifications know how much room it takes");
    dockChanges(rect(500, 0, 500, 800));
    assert.deepEqual([place(), isVisible()], ["bottom-left", true]);
    dockChanges(null);
    assert.equal(place(), "bottom-left", "it does not jump back");
    dockChanges(rect(0, 0, 1000, 800));
    assert.equal(isVisible(), false);
    dockChanges(null);
    assert.deepEqual([place(), isVisible()], ["bottom-right", true]);
});

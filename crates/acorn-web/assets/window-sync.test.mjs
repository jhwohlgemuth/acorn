import assert from "node:assert/strict";
import { test } from "node:test";
import { createWindowSync } from "./window-sync.js";

const connections = new Map();
class FakeBroadcastChannel {
    constructor(topic) {
        this.topic = topic;
        if (!connections.has(topic)) connections.set(topic, new Set());
        connections.get(topic).add(this);
    }
    postMessage(data) {
        for (const peer of connections.get(this.topic)) {
            if (peer !== this) peer.onmessage?.({ data: structuredClone(data) });
        }
    }
    close() { connections.get(this.topic).delete(this); }
}
let nextId = 0;
function environment(origin = "https://acorn.example") {
    const listeners = new Map();
    const stored = new Map();
    return {
        BroadcastChannel: FakeBroadcastChannel,
        crypto: { randomUUID: () => String(++nextId) },
        location: { origin },
        localStorage: { setItem: (key, value) => stored.set(key, value) },
        addEventListener: (type, listener) => {
            if (!listeners.has(type)) listeners.set(type, new Set());
            listeners.get(type).add(listener);
        },
        removeEventListener: (type, listener) => listeners.get(type)?.delete(listener),
        dispatch(type, event) { for (const listener of listeners.get(type) ?? []) listener(event); },
        stored,
    };
}
test("a window knows whether the one that opened it is still there", () => {
    const opener = environment();
    const child = Object.assign(environment(), { opener });
    const sync = createWindowSync(child);
    assert.equal(sync.hasOwner(), true);
    opener.location = { origin: "https://elsewhere.example" };
    assert.equal(sync.hasOwner(), false, "it shows another site");
    Object.assign(opener, { closed: true, location: child.location });
    assert.equal(sync.hasOwner(), false, "it is closed");
    assert.equal(createWindowSync(environment()).hasOwner(), false, "nothing opened it");
});
test("broadcast subscriptions receive peer messages by topic and stop after unsubscribe", () => {
    const left = createWindowSync(environment());
    const right = createWindowSync(environment());
    const received = [];
    const stopLeft = left.subscribe("tool", message => received.push(["left", message]));
    const stopRight = right.subscribe("tool", message => received.push(["right", message]));
    left.publish("tool", { input: "one" });
    right.publish("layout", { input: "ignored" });
    right.publish("tool", { input: "two" });
    stopRight();
    left.publish("tool", { input: "three" });
    stopLeft();
    assert.deepEqual(received, [["right", { input: "one" }], ["left", { input: "two" }]]);
});
test("direct messages are origin checked and storage listeners match their key", () => {
    const source = environment();
    const peer = environment();
    const sync = createWindowSync(source);
    const messages = [];
    source.opener = { postMessage: (payload, origin) => messages.push([payload, origin]) };
    sync.postToOpener({ type: "opened" });
    const stop = sync.onDirect(event => messages.push(event.data));
    source.dispatch("message", { origin: "https://elsewhere.example", data: "ignored" });
    source.dispatch("message", { origin: source.location.origin, data: "accepted" });
    stop();
    source.dispatch("message", { origin: source.location.origin, data: "ignored after stop" });
    const storedChanges = [];
    const stopStorage = sync.subscribeStorage("workspace", value => storedChanges.push(value));
    source.dispatch("storage", { key: "layout" });
    source.dispatch("storage", { key: "workspace", newValue: "updated" });
    stopStorage();
    source.dispatch("storage", { key: "workspace", newValue: "ignored" });
    sync.notifyStorage("workspace");
    assert.ok(source.stored.has("workspace"));
    sync.notifyStorage("workspace", '{"revision":"b"}');
    assert.equal(source.stored.get("workspace"), '{"revision":"b"}', "a change notice is stored as given");
    assert.deepEqual(storedChanges, ["updated"]);
    assert.deepEqual(messages, [[{ type: "opened" }, source.location.origin], "accepted"]);
    assert.equal(peer.stored.size, 0);
});
test("insecure pages without randomUUID still sync with random identifiers", () => {
    const insecure = () => ({ ...environment("http://192.168.0.2:8080"), crypto: { getRandomValues: array => array.fill(++nextId) } });
    const left = createWindowSync(insecure());
    const right = createWindowSync(insecure());
    const received = [];
    right.subscribe("topic", payload => received.push(payload));
    left.publish("topic", "hello");
    const source = insecure();
    createWindowSync(source).notifyStorage("workspace");
    assert.deepEqual(received, ["hello"]);
    assert.match(source.stored.get("workspace"), /^[0-9a-f]{32}$/);
});
// A window of ACORN with a clock of its own, which can open others. Posted messages wait until `deliver`, as they do in a browser.
function desk() {
    const origin = "https://acorn.example";
    const posted = [];
    const open = (opener, name = "") => {
        const timers = new Map();
        const page = {
            ...environment(origin),
            closed: false,
            document: { hasFocus: () => true, visibilityState: "visible" },
            focused: 0,
            name,
            opener,
            clearInterval: (id) => timers.delete(id),
            close() {
                if (page.closed) return;
                page.closed = true;
                page.dispatch("pagehide", { persisted: false });
            },
            focus() { page.focused += 1; },
            open: (url, title) => Object.assign(open(page, title), { url }),
            postMessage: (data, target) => posted.push([page, structuredClone(data), target]),
            setInterval: (check) => { const id = ++nextId; timers.set(id, check); return id; },
            tick(times = 1) { for (let time = 0; time < times; time += 1) for (const check of timers.values()) check(); },
            timers,
        };
        return page;
    };
    const deliver = (source) => {
        for (const [page, data, target] of posted.splice(0)) if (!page.closed && target === origin) page.dispatch("message", { data, origin, source });
    };
    return { deliver, open };
}
const chatOf = (page, isChild, lastWords) => {
    page.acornWindowSync = createWindowSync(page);
    return page.acornWindowSync.link({ isChild, lastWords, name: "chat", type: "test-chat", url: () => "https://acorn.example/?chat" });
};
// A window and the chat that it opened, both running the script and listening.
function linked(text = "half") {
    const { deliver, open } = desk();
    const main = open(null);
    let chat = null;
    main.open = (url, name) => { chat = Object.assign(open(main, name), { url }); return chat; };
    const heard = [];
    const link = chatOf(main, false);
    link.listen((message) => heard.push(message));
    assert.equal(link.open(), true);
    const shown = [];
    const other = chatOf(chat, true, () => text);
    other.listen((message) => shown.push(message));
    return { chat, deliver, heard, link, main, open, other, shown };
}
test("a linked window opens once, hears its opener and is heard in order", () => {
    const { chat, deliver, heard, link, main, other, shown } = linked();
    assert.match(chat.name, /^chat:./);
    assert.deepEqual(heard, [{ type: "opened" }]);
    link.post({ type: "shown", text: "hello" });
    deliver(main);
    assert.deepEqual(shown, [{ type: "shown", text: "hello" }]);
    assert.equal(link.open(), true);
    assert.equal(chat.focused, 1, "a second open brings the same window to the front");
    assert.equal(link.isInFront(), true);
    other.post({ type: "send", text: "last" });
    chat.close();
    assert.deepEqual(heard.slice(1), [{ type: "send", text: "last" }, { type: "closed", message: "half" }], "nothing is lost on the way");
    main.tick(3);
    assert.equal(heard.length, 3, "one close is reported once");
    assert.equal(main.timers.size, 0);
    assert.equal(link.isInFront(), false);
});
test("a linked window that its opener closes still says its last words", () => {
    const { chat, heard, link } = linked("typed");
    link.close();
    assert.equal(chat.closed, true);
    assert.deepEqual(heard.at(-1), { type: "closed", message: "typed" });
});
test("a linked window that crashes is missed, and one that goes back is linked again", () => {
    const { chat, heard, main } = linked();
    chat.dispatch("pagehide", { persisted: true });
    chat.dispatch("pageshow", { persisted: true });
    assert.deepEqual(heard.map(({ type }) => type), ["opened", "closed", "opened"]);
    chat.closed = true;
    main.tick(3);
    assert.deepEqual(heard.at(-1), { type: "closed", message: null });
});
test("a linked window that is seen closing before it says its last words is still heard", () => {
    const { chat, heard, main } = linked("typed");
    chat.closed = true;
    main.tick(2);
    chat.dispatch("pagehide", { persisted: false });
    main.tick(3);
    assert.deepEqual(heard, [{ type: "opened" }, { type: "closed", message: "typed" }]);
});
test("only the two ends of a link hear each other", () => {
    const { chat, heard, main, open, shown } = linked();
    const stranger = open(null);
    const say = (page, source, origin = main.location.origin) => page.dispatch("message", { data: { message: { type: "send" }, type: "test-chat" }, origin, source });
    say(main, stranger);
    say(main, null);
    say(main, chat, "https://elsewhere.example");
    say(chat, stranger);
    main.dispatch("message", { data: { message: { type: "opened" }, type: "test-chat" }, origin: main.location.origin, source: stranger });
    main.dispatch("message", { data: { type: "test-chat" }, origin: main.location.origin, source: chat });
    assert.equal(heard.length, 1);
    assert.deepEqual(shown, []);
    say(main, chat);
    assert.equal(heard.length, 2);
});
test("a linked window says so when it has no opener, and goes along when its opener leaves", () => {
    const { open } = desk();
    for (const opener of [null, { closed: true }, { closed: false, get location() { throw new Error("another site"); } }]) {
        const alone = open(opener);
        const heard = [];
        chatOf(alone, true).listen((message) => heard.push(message));
        assert.deepEqual(heard, [{ type: "left" }]);
    }
    const { chat, main } = linked();
    main.dispatch("pagehide", { persisted: false });
    assert.equal(chat.closed, true);
});
test("a refused window and a replaced listener leave the link usable", () => {
    const { chat, heard, link, main } = linked();
    const later = [];
    const stop = link.listen((message) => heard.push(message));
    link.listen((message) => later.push(message));
    stop();
    chat.close();
    assert.equal(later.length, 1, "an earlier listener that stops does not silence the present one");
    main.open = () => null;
    assert.equal(link.open(), false);
    assert.equal(main.timers.size, 0);
});
test("windows without broadcasts or a script in their opener still work", () => {
    const quiet = createWindowSync({ ...environment(), BroadcastChannel: undefined });
    quiet.publish("topic", "nobody hears this");
    quiet.subscribe("topic", () => {})();
    const source = environment();
    const posted = [];
    source.opener = { closed: false, location: source.location, postMessage: (payload) => posted.push(payload) };
    createWindowSync(source).postToOpener("hello");
    assert.deepEqual(posted, ["hello"]);
});

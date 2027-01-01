// How ACORN's tabs and windows talk to each other. Everything that one window does with another goes through here:
// - `publish` and `subscribe` reach every window of this origin that listens to a topic,
// - `notifyStorage` and `subscribeStorage` say that saved data changed,
// - `open`, `watch`, `post`, `postToOpener` and `onDirect` are for a window and one that it opened,
// - `link` keeps one such pair together, whatever either of them does.
const POLL_MS = 500;
// A window counts as closed as soon as it starts to close, before it says its last words. Only one that stays silent for this many looks is gone.
const SILENT_LOOKS = 3;
// crypto.randomUUID exists only on secure pages; plain-http LAN pages, such as a phone on the dev server, fall back to getRandomValues.
function uniqueId(crypto) {
    return crypto.randomUUID?.() ?? Array.from(crypto.getRandomValues(new Uint8Array(16)), byte => byte.toString(16).padStart(2, "0")).join("");
}
export function createWindowSync(environment) {
    const sender = uniqueId(environment.crypto);
    const channel = (topic) => new environment.BroadcastChannel(topic);
    // Without broadcasts, windows still follow saved data by its storage events.
    const canBroadcast = typeof environment.BroadcastChannel === "function";
    const direct = new Set();
    const isOpen = (other) => Boolean(other) && !other.closed;
    // The window that opened this one, unless it closed or shows another site by now.
    const owner = () => {
        try { return isOpen(environment.opener) && environment.opener.location.origin === environment.location.origin ? environment.opener : null; }
        catch { return null; }
    };
    const sync = {
        // Whether the window that opened this one is still there.
        hasOwner: () => Boolean(owner()),
        publish(topic, payload) {
            if (!canBroadcast) return;
            const connection = channel(topic);
            connection.postMessage({ sender, payload });
            connection.close();
        },
        subscribe(topic, listener) {
            if (!canBroadcast) return () => {};
            const connection = channel(topic);
            connection.onmessage = event => {
                if (event.data?.sender !== sender) listener(event.data?.payload);
            };
            return () => connection.close();
        },
        // Other windows receive `value` as the storage event's new value; without one they receive a unique token.
        notifyStorage(key, value = "") {
            try { environment.localStorage.setItem(key, value || uniqueId(environment.crypto)); } catch {}
        },
        subscribeStorage(key, listener) {
            const changed = event => {
                if (event.key === key) listener(event.newValue);
            };
            environment.addEventListener("storage", changed);
            return () => environment.removeEventListener("storage", changed);
        },
        // Open `url` in a window of its own, whose name starts with `name`. It is null when the browser refuses.
        open(url, name) {
            return environment.open(url, `${name}:${uniqueId(environment.crypto)}`) || null;
        },
        // Call `closed` once `other` is gone. A window that crashed says nothing, so this looks.
        watch(other, closed) {
            let looks = 0;
            const timer = environment.setInterval(() => {
                looks = isOpen(other) ? 0 : looks + 1;
                if (looks < SILENT_LOOKS) return;
                environment.clearInterval(timer);
                closed();
            }, POLL_MS);
            return () => environment.clearInterval(timer);
        },
        post(other, payload) {
            if (isOpen(other)) other.postMessage(payload, environment.location.origin);
        },
        // A message from a window that is going away can arrive without its sender or not at all, so the window that opened this one
        // is called where possible. Everything goes the same way, so it also arrives in order.
        postToOpener(payload) {
            const receive = owner()?.acornWindowSync?.receive;
            if (receive) receive(environment, payload);
            else sync.post(environment.opener, payload);
        },
        // What a window that this one opened says by a direct call. The copy belongs to this window and outlives the other.
        receive(source, payload) {
            const event = { data: JSON.parse(JSON.stringify(payload)), origin: environment.location.origin, source };
            for (const listener of direct) listener(event);
        },
        onDirect(listener) {
            const received = event => {
                if (event.origin === environment.location.origin) listener(event);
            };
            direct.add(listener);
            environment.addEventListener("message", received);
            return () => {
                direct.delete(listener);
                environment.removeEventListener("message", received);
            };
        },
        // One end of a pair: a window and the only one of its kind that it opens, at `url()`. `isChild` says which end this is.
        //
        // Messages are objects with a `type`. Three of them belong to the link: the child says "opened" when it is ready and "closed" when it
        // goes, with the text of `lastWords`, or null if it crashed; the other end says "left" when it goes, and takes the child along.
        link({ isChild, lastWords = () => null, name, type, url }) {
            let child = null;
            let tell = null;
            let unwatch = () => {};
            const peer = () => (isChild ? environment.opener : child);
            const post = (message) => {
                if (isChild) sync.postToOpener({ message, type });
                else sync.post(child, { message, type });
            };
            const drop = () => {
                unwatch();
                child = null;
            };
            const keep = (other) => {
                drop();
                child = other;
                unwatch = sync.watch(other, () => {
                    drop();
                    tell?.({ message: null, type: "closed" });
                });
            };
            const greet = () => {
                if (owner()) post({ type: "opened" });
                else tell?.({ type: "left" });
            };
            sync.onDirect(({ data, source }) => {
                if (data?.type !== type || !data.message) return;
                const { message } = data;
                // Reloading the child closes it and opens it again.
                if (!isChild && message.type === "opened" && source?.opener === environment) keep(source);
                if (!source || source !== peer()) return;
                if (!isChild && message.type === "closed") drop();
                tell?.(message);
            });
            environment.addEventListener("pagehide", () => {
                if (isChild) post({ message: lastWords(), type: "closed" });
                else {
                    post({ type: "left" });
                    child?.close();
                }
            });
            if (isChild) {
                // Back from another page, this one goes on where it was, but the other end heard it close.
                environment.addEventListener("pageshow", ({ persisted }) => { if (persisted && tell) greet(); });
                environment.addEventListener("focus", () => post({ type: "seen" }));
            }
            return {
                // The child still says its last words.
                close: () => child?.close(),
                focus: () => peer()?.focus(),
                // Whether someone works in the child.
                isInFront: () => {
                    try { return isOpen(child) && child.document.visibilityState !== "hidden" && child.document.hasFocus(); }
                    catch { return false; }
                },
                // Hand every message to `listener`.
                listen: (listener) => {
                    tell = listener;
                    if (isChild) greet();
                    return () => { if (tell === listener) tell = null; };
                },
                // Whether the child is open now.
                open: () => {
                    if (isOpen(child)) child.focus();
                    else {
                        const other = sync.open(url(), name);
                        if (other) keep(other);
                    }
                    return isOpen(child);
                },
                post,
            };
        },
    };
    return sync;
}
if (typeof window !== "undefined") {
    window.acornWindowSync = createWindowSync(window);
    window.dispatchEvent(new Event("acorn-window-sync-ready"));
}

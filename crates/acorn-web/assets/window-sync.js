// crypto.randomUUID exists only on secure pages; plain-http LAN pages, such as a phone on the dev server, fall back to getRandomValues.
function uniqueId(crypto) {
    return crypto.randomUUID?.() ?? Array.from(crypto.getRandomValues(new Uint8Array(16)), byte => byte.toString(16).padStart(2, "0")).join("");
}
export function createWindowSync(environment) {
    const sender = uniqueId(environment.crypto);
    const channel = (topic) => new environment.BroadcastChannel(topic);
    return {
        publish(topic, payload) {
            const connection = channel(topic);
            connection.postMessage({ sender, payload });
            connection.close();
        },
        subscribe(topic, listener) {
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
        postToOpener(payload) {
            environment.opener?.postMessage(payload, environment.location.origin);
        },
        onDirect(listener) {
            const received = event => {
                if (event.origin === environment.location.origin) listener(event);
            };
            environment.addEventListener("message", received);
            return () => environment.removeEventListener("message", received);
        },
    };
}
if (typeof window !== "undefined") {
    window.acornWindowSync = createWindowSync(window);
    window.dispatchEvent(new Event("acorn-window-sync-ready"));
}

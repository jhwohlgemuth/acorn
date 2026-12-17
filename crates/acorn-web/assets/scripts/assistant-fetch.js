// SPDX-License-Identifier: MIT
// Oakley browser service request. The bearer stays in page memory; Cancel aborts the fetch.
const request = await dioxus.recv();
window.acornOakley ??= { controller: null, abort() { this.controller?.abort(); } };
const controller = new AbortController();
window.acornOakley.controller?.abort();
window.acornOakley.controller = controller;
try {
    const response = await fetch(request.origin + request.path, {
        method: 'POST',
        mode: 'cors',
        credentials: 'omit',
        redirect: 'error',
        cache: 'no-store',
        referrerPolicy: 'no-referrer',
        headers: { authorization: 'Bearer ' + request.bearer, 'content-type': 'application/json' },
        body: JSON.stringify(request.body),
        signal: controller.signal,
    });
    const body = await response.json().catch(() => null);
    return { Ok: { status: response.status, body } };
} catch (error) {
    return { Err: error?.name === 'AbortError' ? 'cancelled' : 'unavailable' };
} finally {
    if (window.acornOakley.controller === controller) window.acornOakley.controller = null;
}

// SPDX-License-Identifier: MIT
// Oakley service request sent by ACORN Desktop. The page itself may contact no other host.
const request = await dioxus.recv();
try {
    return { Ok: await window.__TAURI__.core.invoke('ask_service', { request }) };
} catch (error) {
    return { Err: typeof error === 'string' ? error : 'unreachable' };
} finally {
    request.bearer = '';
}

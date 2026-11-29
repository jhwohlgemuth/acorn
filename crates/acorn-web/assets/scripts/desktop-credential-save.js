// SPDX-License-Identifier: MIT
const request = await dioxus.recv();
try {
    return { Ok: await window.__TAURI__.core.invoke('save_credential', { request }) };
} catch (error) {
    return { Err: typeof error === 'string' ? error : 'Credential save failed' };
} finally {
    request.secret = '';
}

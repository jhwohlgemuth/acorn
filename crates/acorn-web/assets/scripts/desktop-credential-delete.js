// SPDX-License-Identifier: MIT
const scope = await dioxus.recv();
try {
    return { Ok: await window.__TAURI__.core.invoke('delete_credential', { scope }) };
} catch (error) {
    return { Err: typeof error === 'string' ? error : 'Credential delete failed' };
}

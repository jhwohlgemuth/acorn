// SPDX-License-Identifier: MIT
const operation = await dioxus.recv();
try {
    if (operation.kind === 'select') {
        return { Ok: await window.__TAURI__.core.invoke('select_mcp_configuration', { trusted: operation.trusted }) };
    }
    if (operation.kind === 'run') {
        return { Ok: await window.__TAURI__.core.invoke('run_mcp', { request: operation.request }) };
    }
    return { Err: 'Unsupported MCP operation' };
} catch (error) {
    return { Err: typeof error === 'string' ? error : 'MCP operation failed' };
}

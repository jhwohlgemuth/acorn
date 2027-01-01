// SPDX-License-Identifier: MIT
// Names, titles, descriptions and input schemas of the WebMCP tools, waiting once and up to five seconds for the adapter to load or fail.
if (!window.acornWebMcp && !window.acornWebMcpSettled) {
    await new Promise(resolve => {
        window.addEventListener("acorn-webmcp-ready", resolve, { once: true });
        setTimeout(resolve, 5000);
    });
    window.acornWebMcpSettled = true;
}
return (window.acornWebMcp?.tools ?? []).map(({ description, inputSchema, name, title }) => ({ name, title, description, input: inputSchema }));

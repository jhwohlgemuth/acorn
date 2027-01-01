// SPDX-License-Identifier: MIT
// Run one WebMCP tool; the tool itself checks its input.
const [name, input] = __acornArgs;
const tool = window.acornWebMcp?.tools.find(tool => tool.name === name);
try {
    return tool ? { Ok: await tool.execute(input) } : { Err: "This tool is not available in the browser." };
} catch (error) {
    return { Err: String(error?.message ?? error) };
}

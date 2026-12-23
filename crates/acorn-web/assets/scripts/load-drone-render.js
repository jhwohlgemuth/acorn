// SPDX-License-Identifier: MIT
// Fetch one staged drone render for a project image, check it against the manifest hash, and return a PNG data URL.
const [url, sha256] = __acornArgs;
try {
    const response = await fetch(url);
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    const bytes = new Uint8Array(await response.arrayBuffer());
    if (await window.acornSha256(bytes) !== sha256) throw new Error('the render does not match the model manifest');
    let binary = '';
    for (let start = 0; start < bytes.length; start += 0x8000) binary += String.fromCharCode(...bytes.subarray(start, start + 0x8000));
    return { Ok: `data:image/png;base64,${btoa(binary)}` };
} catch (error) {
    return { Err: error instanceof Error ? error.message : String(error) };
}

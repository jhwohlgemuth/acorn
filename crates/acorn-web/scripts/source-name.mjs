// Shared steps for smoke tests that load loose files or the bundled sample.

/** Close the naming dialog that loose files open, keeping their random name; returns that name. */
export async function keepRandomName(page) {
    const dialog = page.locator("#source-name-dialog");
    await dialog.waitFor();
    const name = await dialog.locator("#source-name").getAttribute("placeholder");
    await page.keyboard.press("Escape");
    await dialog.waitFor({ state: "detached" });
    return name;
}
/** Open the sample's top-level folder in an already open file tree. */
export async function openSampleFolder(tree) {
    const summary = tree.locator(".file-tree details > summary").filter({ hasText: "Sample data" });
    if (await summary.locator("..").getAttribute("open") === null) await summary.click();
}

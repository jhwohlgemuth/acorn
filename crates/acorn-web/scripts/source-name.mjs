// Shared steps for smoke tests that load loose files or the bundled sample.

/** Folder that content added now goes into: today's date where the browser runs, as `YYYY-MM-DD`. */
export function todayFolder(page) {
    return page.evaluate(() => {
        const now = new Date();
        return [now.getFullYear(), now.getMonth() + 1, now.getDate()].map((part) => String(part).padStart(2, "0")).join("-");
    });
}
/** Open the sample's top-level folder in an already open file tree. */
export async function openSampleFolder(tree) {
    const summary = tree.locator(".file-tree details > summary").filter({ hasText: "Sample data" });
    if (await summary.locator("..").getAttribute("open") === null) await summary.click();
}

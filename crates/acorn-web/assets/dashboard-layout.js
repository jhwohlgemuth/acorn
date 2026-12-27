// Size-limited access to the saved dashboard layout. The app validates its contents; this only guards the browser's copy.
function createDashboardLayoutStorage(storage = () => window.localStorage) {
    const key = "acorn.dashboard.layout.v1";
    const limit = 4096;
    const schema = 2;
    const read = () => {
        try {
            const text = storage().getItem(key);
            return text && text.length <= limit ? text : null;
        } catch { return null; }
    };
    // A layout saved by a newer version of the app is kept, because this version cannot read all of it.
    const newer = () => {
        try { return JSON.parse(storage().getItem(key))?.schema > schema; }
        catch { return false; }
    };
    const clear = () => {
        try { storage().removeItem(key); return true; }
        catch { return false; }
    };
    const reset = () => !newer() && clear();
    const write = (text) => {
        if (text.length > limit || newer()) return false;
        try { storage().setItem(key, text); return true; }
        catch { return false; }
    };
    return { clear, read, reset, write };
}
if (typeof window !== "undefined") {
    window.acornDashboardLayout = createDashboardLayoutStorage();
    if (typeof window.dispatchEvent === "function") window.dispatchEvent(new Event("acorn-dashboard-layout-ready"));
}

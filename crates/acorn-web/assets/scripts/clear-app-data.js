// SPDX-License-Identifier: MIT
window.acornWorkspace?.cancel();
window.acornRemote?.cancel();
let workspaceDeleted = false;
let remoteDeleted = false;
let tracesDeleted = false;
try { workspaceDeleted = await window.acornWorkspaceStorage?.delete() ?? false; } catch {}
try { remoteDeleted = window.acornRemote?.clearData() ?? false; } catch {}
try { indexedDB.deleteDatabase('acorn.presentations.v1'); } catch {}
try { localStorage.removeItem('acorn.v1.bookmarks.planning'); } catch {}
try { localStorage.removeItem('acorn.v1.bookmarks.portfolio'); } catch {}
try { localStorage.removeItem('acorn.v1.notes.oakley'); } catch {}
// Opened folders are remembered by name, and saved graph layouts name the files that they were drawn from.
try {
    const graphsDeleted = window.acornGraphView?.clear() ?? false;
    const foldersDeleted = await window.acornWorkspace?.forgetAllLocal() ?? false;
    tracesDeleted = graphsDeleted && foldersDeleted;
} catch {}
return [workspaceDeleted, remoteDeleted, tracesDeleted];

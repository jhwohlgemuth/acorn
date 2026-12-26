// SPDX-License-Identifier: MIT
window.acornWorkspace?.cancel();
window.acornRemote?.cancel();
let workspaceDeleted = false;
let remoteDeleted = false;
try { workspaceDeleted = await window.acornWorkspaceStorage?.delete() ?? false; } catch {}
try { remoteDeleted = window.acornRemote?.clearData() ?? false; } catch {}
try { indexedDB.deleteDatabase('acorn.presentations.v1'); } catch {}
try { localStorage.removeItem('acorn.planning.bookmarks.v1'); } catch {}
try { localStorage.removeItem('acorn.portfolio.bookmarks.v1'); } catch {}
return [workspaceDeleted, remoteDeleted];

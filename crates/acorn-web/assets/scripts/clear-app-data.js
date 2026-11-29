// SPDX-License-Identifier: MIT
window.acornWorkspace?.cancel();
window.acornRemote?.cancel();
let workspaceDeleted = false;
let remoteDeleted = false;
try { workspaceDeleted = await window.acornWorkspaceStorage?.delete() ?? false; } catch {}
try { remoteDeleted = window.acornRemote?.clearData() ?? false; } catch {}
return [workspaceDeleted, remoteDeleted];

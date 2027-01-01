// SPDX-License-Identifier: MIT
if (window.acornChrome) window.acornChrome.theme.reset();
try { localStorage.removeItem('acorn.v1.state.sidebar.closed'); sessionStorage.removeItem('acorn-sidebar-collapsed'); } catch {}
try { localStorage.removeItem('acorn.v1.appearance.oakley'); localStorage.removeItem('acorn.v1.appearance.oakley-dock'); localStorage.removeItem('acorn.v1.state.oakley.hidden'); localStorage.removeItem('acorn.v1.state.oakley.notices'); } catch {}
try { localStorage.removeItem('acorn.v1.state.saved-note.hidden'); } catch {}
let tabsCleared = true;
try { localStorage.removeItem('acorn.v1.layout.tabs'); localStorage.removeItem('acorn.v1.settings.portfolio'); localStorage.removeItem('acorn.v1.view.globe'); localStorage.removeItem('acorn.v1.settings.loader'); } catch { tabsCleared = false; }
const tourCleared = window.acornChrome?.tour.reset() ?? false;
const layoutCleared = window.acornDashboardLayout?.clear() ?? false;
const graphCleared = window.acornGraphView?.clear() ?? false;
const sectionsCleared = window.acornSettingsSections?.clear() ?? false;
return tourCleared && layoutCleared && graphCleared && sectionsCleared && tabsCleared;

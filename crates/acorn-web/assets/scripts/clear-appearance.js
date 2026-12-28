// SPDX-License-Identifier: MIT
if (window.acornChrome) window.acornChrome.theme.reset();
try { localStorage.removeItem('acorn-sidebar-collapsed'); sessionStorage.removeItem('acorn-sidebar-collapsed'); } catch {}
try { localStorage.removeItem('acorn-oakley-avatar'); localStorage.removeItem('acorn-oakley-hidden'); } catch {}
try { localStorage.removeItem('acorn-saved-note-hidden'); } catch {}
let tabsCleared = true;
try { localStorage.removeItem('acorn.tabs.v1'); localStorage.removeItem('acorn.portfolio.v1'); localStorage.removeItem('acorn.geospatial.v1'); } catch { tabsCleared = false; }
const tourCleared = window.acornChrome?.tour.reset() ?? false;
const layoutCleared = window.acornDashboardLayout?.clear() ?? false;
const graphCleared = window.acornGraphView?.clear() ?? false;
const sectionsCleared = window.acornSettingsSections?.clear() ?? false;
return tourCleared && layoutCleared && graphCleared && sectionsCleared && tabsCleared;

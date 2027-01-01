// SPDX-License-Identifier: MIT
const report = () => { if (document.visibilityState === 'hidden') dioxus.send(null); };
document.addEventListener('visibilitychange', report);
await dioxus.recv();
document.removeEventListener('visibilitychange', report);

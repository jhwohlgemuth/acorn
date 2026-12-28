// SPDX-License-Identifier: MIT
// Puts the popup of a dashboard tile beside the mark it explains: above it, or below where the window has no room above.
//
// The app draws a new popup for each mark and names the mark with data-anchor. Clicking a popup closes it, which this
// does when people press Escape or tap somewhere else.
const grid = document.querySelector('.portfolio-dashboard');
const gap = 8;
const place = (popup) => {
    const anchor = popup.closest('.dashboard-tile-content')?.querySelector('[data-anchor=true]')?.getBoundingClientRect();
    const frame = popup.offsetParent;
    if (!anchor || !frame) return;
    const origin = frame.getBoundingClientRect();
    const { offsetHeight: height, offsetWidth: width } = popup;
    const right = document.documentElement.clientWidth - width - gap;
    const above = anchor.top - height - gap;
    const left = Math.max(gap, Math.min(anchor.left + anchor.width / 2 - width / 2, right));
    const top = above >= gap || anchor.bottom + gap + height > innerHeight ? above : anchor.bottom + gap;
    popup.style.left = `${Math.round(left - origin.left - frame.clientLeft)}px`;
    popup.style.top = `${Math.round(top - origin.top - frame.clientTop)}px`;
};
const close = (event) => {
    if (!grid.isConnected) ['keydown', 'pointerdown'].forEach((name) => document.removeEventListener(name, close, true));
    else {
        const popup = grid.querySelector('.tile-popup');
        const elsewhere = event.type === 'pointerdown' && !popup?.closest('.dashboard-tile-content').contains(event.target);
        if (popup && (elsewhere || event.key === 'Escape')) popup.click();
    }
};
if (grid) {
    new MutationObserver((changes) => {
        for (const node of changes.flatMap(({ addedNodes }) => [...addedNodes])) if (node.matches?.('.tile-popup')) place(node);
    }).observe(grid, { childList: true, subtree: true });
    ['keydown', 'pointerdown'].forEach((name) => document.addEventListener(name, close, true));
}

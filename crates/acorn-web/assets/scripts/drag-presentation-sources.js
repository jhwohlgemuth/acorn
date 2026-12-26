// SPDX-License-Identifier: MIT
// Dragging a row's handle moves the row under the pointer and marks where it will land; the order changes on release.
// However the lists change, rows slide from where they were seen to where they now are, and new rows fade in.
const list = document.querySelector('.presentation-sources ol');
const panel = list?.parentElement;
const reduced = matchMedia('(prefers-reduced-motion: reduce)');
let drag;
let motions = [];
let places = new Map();
const shifted = (by) => `translateY(${by.toFixed(1)}px)`;
const rows = () => [...panel.querySelectorAll('li')];
const place = (row) => row.getBoundingClientRect().top - row.parentElement.getBoundingClientRect().top;
const remember = () => { places = new Map(rows().map((row) => [row, place(row)])); };
const settle = () => {
    motions.forEach((motion) => motion.cancel());
    motions = [];
    list.style.removeProperty('overflow');
    rows().forEach((row) => row.style.removeProperty('transform'));
};
const slide = () => {
    settle();
    if (reduced.matches) return;
    const moves = rows().map((row) => [row, places.has(row) ? places.get(row) - place(row) : undefined]).filter(([, by]) => by !== 0);
    // A list that fits must not show a scrollbar while its rows are still on their way.
    if (list.scrollHeight <= list.clientHeight) list.style.overflow = 'hidden';
    const started = moves.map(([row, by]) => {
        const keyframes = by === undefined ? { opacity: [0, 1] } : { transform: [shifted(by), shifted(0)] };
        return row.animate(keyframes, { duration: 200, easing: 'cubic-bezier(.2, 0, 0, 1)' });
    });
    motions = started;
    Promise.allSettled(started.map((motion) => motion.finished)).then(() => { if (motions === started) settle(); });
};
const others = () => [...list.children].filter((row) => row !== drag.row);
const clear = () => others().forEach((row) => row.removeAttribute('data-drop'));
const follow = () => {
    const rest = others();
    const middle = (row) => { const box = row.getBoundingClientRect(); return box.top + box.height / 2; };
    drag.to = rest.filter((row) => middle(row) < drag.y).length;
    // The row stays within the list, which would otherwise grow and scroll without end.
    const by = Math.min(Math.max(drag.y - drag.start + list.scrollTop - drag.scroll, drag.highest), drag.lowest);
    drag.row.style.transform = shifted(by);
    clear();
    if (drag.to !== drag.from) (rest[drag.to] ?? rest.at(-1)).setAttribute('data-drop', rest[drag.to] ? 'before' : 'after');
};
const scroll = () => {
    if (!drag) return;
    const box = list.getBoundingClientRect();
    const before = list.scrollTop;
    if (drag.y < box.top + 24) list.scrollTop -= 6;
    else if (drag.y > box.bottom - 24) list.scrollTop += 6;
    if (list.scrollTop !== before) follow();
    requestAnimationFrame(scroll);
};
const finish = (commit) => {
    if (!drag) return;
    const { from, id, row, to } = drag;
    clear();
    remember();
    row.removeAttribute('data-dragging');
    drag = undefined;
    if (list.hasPointerCapture(id)) list.releasePointerCapture(id);
    // A dropped row stays under the pointer until the new order is on the page; any other slides back.
    if (commit && to !== from) dioxus.send([from, to]);
    else slide();
};
const escape = (event) => {
    if (!list.isConnected) window.removeEventListener('keydown', escape, true);
    else if (drag && event.key === 'Escape') {
        event.preventDefault();
        event.stopImmediatePropagation();
        finish(false);
    }
};
list?.addEventListener('pointerdown', (event) => {
    const row = event.target.closest('.presentation-drag')?.closest('li');
    if (!row || drag || event.button !== 0) return;
    settle();
    const from = [...list.children].indexOf(row);
    const box = row.getBoundingClientRect();
    const highest = list.firstElementChild.getBoundingClientRect().top - box.top;
    const lowest = list.lastElementChild.getBoundingClientRect().bottom - box.bottom;
    drag = { from, highest, id: event.pointerId, lowest, row, scroll: list.scrollTop, start: event.clientY, to: from, y: event.clientY };
    // The list keeps the pointer, so a row that moves in the page cannot lose it.
    list.setPointerCapture(event.pointerId);
    row.setAttribute('data-dragging', '');
    requestAnimationFrame(scroll);
});
list?.addEventListener('pointermove', (event) => {
    if (drag?.id !== event.pointerId) return;
    drag.y = event.clientY;
    follow();
});
// Chromium takes a quick drag for a fling, and then ignores the next tap anywhere on the page.
list?.addEventListener('touchmove', (event) => { if (drag) event.preventDefault(); }, { passive: false });
list?.addEventListener('pointerup', (event) => { if (drag?.id === event.pointerId) finish(true); });
list?.addEventListener('pointercancel', () => finish(false));
list?.addEventListener('lostpointercapture', () => finish(false));
window.addEventListener('keydown', escape, true);
if (panel) {
    ['click', 'keydown'].forEach((name) => panel.addEventListener(name, remember, true));
    const isRow = (node) => node.nodeName === 'LI';
    new MutationObserver((records) => {
        if (records.some(({ addedNodes, removedNodes }) => [...addedNodes, ...removedNodes].some(isRow))) slide();
    }).observe(panel, { childList: true, subtree: true });
}
await dioxus.recv();

// SPDX-License-Identifier: MIT
// What editing the dashboard needs from the page: following a pointer that drags a tile by its handle or its corner,
// keeping focus on a control whose tile moves, and sliding tiles to their new places. The app decides every result.
//
// Tiles are measured once, when a drag starts, so the same pointer position always asks for the same result while the
// grid previews it. Tiles slide with animations rather than a view transition, which takes clicks away from the page
// until it ends.
const grid = document.querySelector('.portfolio-dashboard');
const edge = 64;
const reduced = matchMedia('(prefers-reduced-motion: reduce)');
let columns = 0;
let drag;
// The control people last used in the grid. Moving its tile in the page makes the browser drop focus.
let focused;
let motions = [];
// Where tiles were seen before a change people asked for, and nothing before any other change.
let seen;
const slots = () => [...grid.querySelectorAll('.dashboard-slot')];
const held = () => grid.querySelector('.dashboard-drag-handle[aria-pressed=true]');
const corner = (slot) => { const [own, all] = [slot.getBoundingClientRect(), grid.getBoundingClientRect()]; return { x: own.left - all.left, y: own.top - all.top }; };
const remember = () => { seen = grid.dataset.editing === 'true' ? new Map(slots().map((slot) => [slot, corner(slot)])) : undefined; };
const settle = () => { motions.forEach((motion) => motion.cancel()); motions = []; };
const slide = () => {
    settle();
    const from = seen;
    seen = undefined;
    if (!from || reduced.matches) return;
    const moves = slots().filter((slot) => from.has(slot)).map((slot) => {
        const [before, after] = [from.get(slot), corner(slot)];
        return [slot, before.x - after.x, before.y - after.y];
    });
    motions = moves.filter(([, x, y]) => Math.abs(x) >= 1 || Math.abs(y) >= 1).map(([slot, x, y]) =>
        slot.animate({ transform: [`translate(${x.toFixed(1)}px,${y.toFixed(1)}px)`, 'none'] }, { duration: 180, easing: 'cubic-bezier(.2, 0, 0, 1)' }));
};
const refocus = () => {
    if (document.activeElement === document.body && focused?.isConnected) {
        const handle = focused.closest('.dashboard-tile').querySelector('.dashboard-drag-handle');
        (focused.disabled ? handle : focused)?.focus({ preventScroll: true });
    }
    held()?.closest('.dashboard-slot').scrollIntoView({ block: 'nearest' });
};
const inside = ({ bottom, left, right, top }, x, y) => x >= left && x < right && y >= top && y < bottom;
const relative = (box, origin) => ({ bottom: box.bottom - origin.top, left: box.left - origin.left, right: box.right - origin.left, top: box.top - origin.top });
const scrollerOf = (node) => {
    let parent = node.parentElement;
    while (parent && parent !== document.body && !(parent.scrollHeight > parent.clientHeight + 1 && /auto|scroll/.test(getComputedStyle(parent).overflowY))) parent = parent.parentElement;
    return parent && parent !== document.body ? parent : document.scrollingElement;
};
const send = (phase) => {
    const { action, columns, over, rows, tile } = drag;
    remember();
    dioxus.send({ kind: 'pointer', action, columns, over, phase, rows, tile });
};
const follow = () => {
    const origin = grid.getBoundingClientRect();
    const [x, y] = [drag.x - origin.left, drag.y - origin.top];
    const columns = Math.round((x - drag.startX) / drag.column);
    const rows = Math.round((y - drag.startY) / drag.row);
    // Between tiles, the last tile still counts. Outside the grid, the tile goes back to where it was.
    const over = inside(drag.area, x, y) ? drag.places.find(({ box }) => inside(box, x, y))?.tile ?? drag.over : drag.tile;
    if (columns === drag.columns && rows === drag.rows && over === drag.over) return;
    Object.assign(drag, { columns, over, rows });
    send('preview');
};
const scroll = () => {
    if (!drag) return;
    const { scroller } = drag;
    const page = scroller === document.scrollingElement;
    const [top, bottom] = page ? [0, innerHeight] : [scroller.getBoundingClientRect().top, scroller.getBoundingClientRect().bottom];
    const by = Math.min(0, drag.y - top - edge) + Math.max(0, drag.y - bottom + edge);
    const before = scroller.scrollTop;
    if (drag.moved && by !== 0) scroller.scrollTop += Math.sign(by) * Math.min(14, 2 + Math.abs(by) / 4);
    if (scroller.scrollTop !== before) follow();
    requestAnimationFrame(scroll);
};
const finish = (phase) => {
    if (!drag) return;
    send(phase);
    const { handle, id } = drag;
    drag = undefined;
    delete grid.dataset.dragging;
    if (grid.hasPointerCapture(id)) grid.releasePointerCapture(id);
    handle.focus({ preventScroll: true });
};
const escape = (event) => {
    if (!grid.isConnected) window.removeEventListener('keydown', escape, true);
    else if (drag && event.key === 'Escape') {
        event.preventDefault();
        event.stopImmediatePropagation();
        finish('cancel');
    }
};
grid?.addEventListener('pointerdown', (event) => {
    const handle = event.target.closest('.dashboard-drag-handle:enabled,.dashboard-resize-handle');
    if (!handle || drag || event.button !== 0) return;
    settle();
    const style = getComputedStyle(grid);
    const [gap, origin] = [Number.parseFloat(style.rowGap), grid.getBoundingClientRect()];
    const tile = handle.closest('[data-tile-id]').dataset.tileId;
    drag = {
        action: handle.matches('.dashboard-resize-handle') ? 'resize' : 'move',
        area: relative(origin, origin),
        column: (origin.width + gap) / 12,
        columns: 0,
        handle: handle.closest('.dashboard-tile').querySelector('.dashboard-drag-handle'),
        id: event.pointerId,
        moved: false,
        over: tile,
        places: slots().map((slot) => ({ box: relative(slot.getBoundingClientRect(), origin), tile: slot.querySelector('[data-tile-id]').dataset.tileId })),
        row: Math.min(...style.gridTemplateRows.split(' ').map(Number.parseFloat)) + gap,
        rows: 0,
        scroller: scrollerOf(grid),
        startX: event.clientX - origin.left,
        startY: event.clientY - origin.top,
        tile,
        x: event.clientX,
        y: event.clientY,
    };
    grid.dataset.dragging = drag.action;
    // The grid keeps the pointer, so a tile that moves in the page cannot lose it.
    grid.setPointerCapture(event.pointerId);
    requestAnimationFrame(scroll);
});
grid?.addEventListener('pointermove', (event) => {
    if (drag?.id !== event.pointerId) return;
    Object.assign(drag, { moved: true, x: event.clientX, y: event.clientY });
    follow();
});
// Chromium takes a quick drag for a fling, and then ignores the next tap anywhere on the page.
grid?.addEventListener('touchmove', (event) => { if (drag) event.preventDefault(); }, { passive: false });
grid?.addEventListener('pointerup', (event) => { if (drag?.id === event.pointerId) finish('drop'); });
grid?.addEventListener('pointercancel', () => finish('cancel'));
grid?.addEventListener('lostpointercapture', () => finish('cancel'));
window.addEventListener('keydown', escape, true);
// A mouse click on a handle is the end of a drag. Only a keyboard or a screen reader picks a tile up by clicking.
grid?.addEventListener('click', (event) => { if (event.detail > 0 && event.target.closest('.dashboard-drag-handle')) event.stopPropagation(); }, true);
if (grid) {
    const page = grid.closest('.portfolio-dashboard-section');
    ['change', 'click', 'keydown'].forEach((name) => page.addEventListener(name, remember, true));
    // Using anything other than the handle of a tile that was picked up puts the tile back.
    const leave = ({ target, type }) => {
        if (!grid.isConnected) ['focusin', 'pointerdown'].forEach((name) => document.removeEventListener(name, leave, true));
        else {
            const handle = held();
            focused = grid.contains(target) && target.matches('button,select') ? target : undefined;
            if (handle && (handle !== target || type === 'pointerdown')) dioxus.send({ kind: 'leave' });
        }
    };
    ['focusin', 'pointerdown'].forEach((name) => document.addEventListener(name, leave, true));
    // What changes inside a tile, such as the popup of a mark, moves no tile.
    const moves = ({ target }) => !target.closest('.dashboard-tile-content');
    new MutationObserver((changes) => { if (changes.some(moves)) { slide(); refocus(); } }).observe(grid, { attributeFilter: ['style'], childList: true, subtree: true });
    new ResizeObserver(() => {
        const count = getComputedStyle(grid).gridTemplateColumns.split(' ').length;
        if (count === columns) return;
        columns = count;
        dioxus.send({ kind: 'columns', count });
    }).observe(grid);
}
await dioxus.recv();

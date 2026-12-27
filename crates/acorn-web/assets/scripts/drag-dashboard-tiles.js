// SPDX-License-Identifier: MIT
// Follows a pointer that drags a tile by its handle or its corner. Tiles are measured once, when the drag starts, so the
// same pointer position always asks for the same result while the grid previews it; the app decides what that result is.
const grid = document.querySelector('.portfolio-dashboard');
const edge = 64;
let drag;
const inside = ({ bottom, left, right, top }, x, y) => x >= left && x < right && y >= top && y < bottom;
const relative = (box, origin) => ({ bottom: box.bottom - origin.top, left: box.left - origin.left, right: box.right - origin.left, top: box.top - origin.top });
const scrollerOf = (node) => {
    let parent = node.parentElement;
    while (parent && parent !== document.body && !(parent.scrollHeight > parent.clientHeight + 1 && /auto|scroll/.test(getComputedStyle(parent).overflowY))) parent = parent.parentElement;
    return parent && parent !== document.body ? parent : document.scrollingElement;
};
const send = (phase) => {
    const { action, columns, over, rows, tile, wide } = drag;
    dioxus.send({ action, columns, over, phase, rows, tile, wide });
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
    const { id } = drag;
    drag = undefined;
    delete grid.dataset.dragging;
    if (grid.hasPointerCapture(id)) grid.releasePointerCapture(id);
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
    const style = getComputedStyle(grid);
    const [gap, origin] = [Number.parseFloat(style.rowGap), grid.getBoundingClientRect()];
    const tile = handle.closest('[data-tile-id]').dataset.tileId;
    drag = {
        action: handle.matches('.dashboard-resize-handle') ? 'resize' : 'move',
        area: relative(origin, origin),
        column: (origin.width + gap) / 12,
        columns: 0,
        id: event.pointerId,
        moved: false,
        over: tile,
        places: [...grid.querySelectorAll('.dashboard-slot')].map((slot) => ({ box: relative(slot.getBoundingClientRect(), origin), tile: slot.querySelector('[data-tile-id]').dataset.tileId })),
        row: Math.min(...style.gridTemplateRows.split(' ').map(Number.parseFloat)) + gap,
        rows: 0,
        scroller: scrollerOf(grid),
        startX: event.clientX - origin.left,
        startY: event.clientY - origin.top,
        tile,
        wide: style.gridTemplateColumns.split(' ').length === 12,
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
await dioxus.recv();

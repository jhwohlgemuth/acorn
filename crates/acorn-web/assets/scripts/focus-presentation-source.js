// SPDX-License-Identifier: MIT
// Focus a control of one project in the presentation dialog once the changed list is on the page, or what lists the
// projects left out when none is given. The project is found by its path, because another key may have moved it by then.
const [name, path] = __acornArgs;
const held = document.activeElement;
requestAnimationFrame(() => {
    const active = document.activeElement;
    // Focus that has moved on since stays where the person put it.
    if (active !== held && active !== document.body) return;
    const list = document.querySelector('.presentation-sources ol');
    const row = [...(list?.children ?? [])].find((item) => item.dataset.source === path);
    const control = row ? [...row.querySelectorAll('button')].find((button) => button.id.startsWith('presentation-' + name + '-')) : document.getElementById('presentation-left-out');
    control?.focus({ preventScroll: true });
    (row ? list : control)?.scrollIntoView({ block: 'nearest' });
    // Rows may still be sliding, so the list scrolls to the row's place in the layout and not to where it is drawn.
    if (row) {
        const top = row.offsetTop - (row.offsetParent === list ? 0 : list.offsetTop);
        const lowest = top + row.offsetHeight - list.clientHeight;
        list.scrollTop = Math.min(Math.max(list.scrollTop, lowest), top);
    }
});

// SPDX-License-Identifier: MIT
// Opens the Skills tab holding the section the URL fragment names, then scrolls to it.
// The router can drop the fragment while loading, so index.html captures it first.
const initial = window.acornInitialSkillsFragment || location.hash.slice(1);
window.acornInitialSkillsFragment = '';
const show = (target) => {
    const panel = target.closest('[role=tabpanel]');
    if (panel?.hidden) document.getElementById(panel.getAttribute('aria-labelledby'))?.click();
    if (target instanceof HTMLDetailsElement) target.open = true;
    // Let a tab switch render before scrolling.
    requestAnimationFrame(() => requestAnimationFrame(() => target.scrollIntoView({ block: 'start' })));
};
const reveal = (fragment) => {
    const id = decodeURIComponent(fragment);
    const found = id ? document.getElementById(id) : null;
    if (found) {
        show(found);
    } else if (id) {
        // Sections render after the bundled skill check, so wait briefly for the target to appear.
        const observer = new MutationObserver(() => {
            const target = document.getElementById(id);
            if (target) {
                observer.disconnect();
                show(target);
            }
        });
        observer.observe(document.body, { childList: true, subtree: true });
        setTimeout(() => observer.disconnect(), 10_000);
    }
};
if (initial) {
    history.replaceState(history.state, '', '#' + initial);
    reveal(initial);
}
if (!window.acornSkillsFragmentListener) {
    window.acornSkillsFragmentListener = true;
    window.addEventListener('hashchange', () => {
        if (document.querySelector('.skills-panel')) reveal(location.hash.slice(1));
    });
}

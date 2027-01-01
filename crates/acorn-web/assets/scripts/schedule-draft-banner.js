// SPDX-License-Identifier: MIT
const state = document.__draftBannerState || (document.__draftBannerState = {});
clearTimeout(state.pending);
clearTimeout(state.hide);
const find = () => document.querySelector('.editor-draft');
const startProgress = (banner, duration) => {
    if (state.progress) state.progress.cancel();
    state.progress = null;
    const bar = banner.querySelector('.editor-draft-progress');
    if (bar && !matchMedia('(prefers-reduced-motion: reduce)').matches) {
        state.progress = bar.animate([{ transform: 'scaleX(1)' }, { transform: 'scaleX(0)' }], { duration, fill: 'forwards' });
    }
};
// In the order in which they are tried.
const PLACES = ['bottom-right', 'bottom-left', 'top-right', 'top-left'];
const CHAT = '.oakley-dock[data-open=true] .oakley-chat';
const CONTROLS = '.run-actions, .editor-toolbar button, .editor-annotation-nav:not([hidden])';
const boxes = (selector) => [...document.querySelectorAll(selector)].filter((node) => node.checkVisibility()).map((node) => node.getBoundingClientRect());
const overlap = (left, right) => {
    const width = Math.min(left.right, right.right) - Math.max(left.left, right.left);
    const height = Math.min(left.bottom, right.bottom) - Math.max(left.top, right.top);
    return width > 0 && height > 0 ? width * height : 0;
};
// Show the notice where it covers the least, or not at all while it would cover the chat.
const place = () => {
    const banner = find();
    if (!banner) return;
    const [chat, controls] = [boxes(CHAT), boxes(CONTROLS)];
    const isVisible = banner.classList.contains('is-visible');
    const current = isVisible ? [banner.dataset.place] : [];
    // Measure where it stands, not where it is on its way there.
    banner.style.transition = 'none';
    banner.style.transform = 'none';
    const found = [...current, ...PLACES].map((name) => {
        banner.dataset.place = name;
        const box = banner.getBoundingClientRect();
        const covered = (others) => others.reduce((sum, other) => sum + overlap(box, other), 0);
        return { chat: covered(chat), controls: covered(controls), height: box.height, name };
    });
    const best = found.reduce((left, right) => (right.chat - left.chat || right.controls - left.controls) < 0 ? right : left);
    banner.dataset.place = best.name;
    // The notifications make room for it.
    document.documentElement.style.setProperty('--draft-height', `${Math.ceil(best.height)}px`);
    banner.style.transform = '';
    banner.getBoundingClientRect();
    banner.style.transition = '';
    banner.classList[best.chat ? 'remove' : 'add']('is-visible');
};
const stop = () => {
    if (state.stop) state.stop();
    state.stop = null;
};
// The chat can open and the text of the notice can change while it shows.
const watch = (banner) => {
    stop();
    // It reports once when it starts, while the notice still slides in.
    let isStarted = false;
    const size = new ResizeObserver(() => {
        if (isStarted) place();
        isStarted = true;
    });
    const dock = new MutationObserver(place);
    const [chat, docked] = [document.querySelector('.oakley-dock .oakley-chat'), document.querySelector('.oakley-dock')];
    // The chat is not in its place before it has slid there.
    const settled = ({ target }) => { if (target === docked) place(); };
    size.observe(banner);
    if (chat) size.observe(chat);
    if (docked) {
        dock.observe(docked, { attributeFilter: ['data-open', 'data-position'] });
        docked.addEventListener('transitionend', settled);
    }
    window.addEventListener('resize', place);
    state.stop = () => {
        size.disconnect();
        dock.disconnect();
        if (docked) docked.removeEventListener('transitionend', settled);
        window.removeEventListener('resize', place);
    };
};
const banner = find();
if (banner) startProgress(banner, 10000);
state.hide = setTimeout(() => {
    stop();
    const current = find();
    if (current) current.classList.remove('is-visible');
}, 10000);
state.pending = setTimeout(() => {
    const current = find();
    if (current) {
        place();
        watch(current);
        if (!banner) startProgress(current, 9700);
    }
}, 300);
